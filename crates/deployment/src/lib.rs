//! Applies plans to an installation so that every change can be undone, even after the
//! process dies halfway. See docs/despliegue.md for the reasoning behind each step.

mod files;
mod lock;
mod recovery;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gummi_core::{
    Blocker, ChangeKind, Content, DesiredFile, ManagedFile, Observed, Original, Plan, PlanError,
    RelativePath, Resolution,
};
use gummi_storage::{Journal, Leftover, Operation, Step, StorageError};

pub use files::fingerprint;
pub use lock::InstallationLock;
pub use recovery::Recovery;

/// GummiHub's own folder inside an installation. Being there guarantees the same volume, so
/// files enter and leave the game by renaming, and the record travels with the files.
const FOLDER: &str = ".gummihub";
const JOURNAL: &str = "deployment.db";
const STAGING: &str = "staging";
const BACKUP: &str = "backup";
const PRESERVED: &str = "preserved";
/// Left free after staging so the volume, often the system one, is never filled.
const SPACE_MARGIN: u64 = 256 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum DeployError {
    #[error("another operation is using this installation")]
    Busy,
    #[error("an interrupted operation must be recovered first")]
    RecoveryRequired,
    #[error(transparent)]
    Blocked(#[from] Blocker),
    #[error(transparent)]
    Plan(#[from] PlanError),
    #[error("\"{0}\" is outside the folders this game allows")]
    NotAllowed(RelativePath),
    #[error("the files changed after the plan was shown")]
    PlanChanged,
    #[error("there are unresolved conflicts")]
    Conflicts,
    #[error("{required} bytes are needed and {available} are free")]
    NoSpace { required: u64, available: u64 },
    #[error("\"{0}\" does not have the expected content")]
    WrongContent(PathBuf),
    #[error("\"{0}\" appeared or changed while the files were being placed")]
    Interfered(PathBuf),
    #[error("GummiHub's folder is not a normal folder")]
    UnsafeFolder,
    #[error("{path}: {error}", path = path.display())]
    Io { path: PathBuf, error: io::Error },
    #[error(transparent)]
    Journal(#[from] StorageError),
    /// The change failed and undoing it failed too. The journal is kept for recovery.
    #[error("{cause}. The previous state could not be restored yet: {rollback}")]
    RollbackFailed {
        cause: Box<DeployError>,
        rollback: Box<DeployError>,
    },
}

type Result<T> = std::result::Result<T, DeployError>;

#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    Clean,
    /// Another process is working on the installation.
    Busy,
    /// An operation was cut short. Nothing else may run until it is recovered.
    Interrupted,
}

/// Looks at an installation without creating anything in it.
pub fn status(root: &Path) -> Result<Status> {
    let folder = root.join(FOLDER);
    if !files::exists(&folder)? {
        return Ok(Status::Clean);
    }
    files::require_real_folder(&folder)?;
    if !files::exists(&folder.join(JOURNAL))? {
        return Ok(Status::Clean);
    }
    match hold_still(root) {
        Ok(_) => Ok(Status::Clean),
        Err(DeployError::Busy) => Ok(Status::Busy),
        Err(DeployError::RecoveryRequired) => Ok(Status::Interrupted),
        Err(error) => Err(error),
    }
}

/// Keeps an installation as it is, for example while the game starts. Fails if it was left
/// halfway through an operation.
pub fn hold_still(root: &Path) -> Result<InstallationLock> {
    let lock = InstallationLock::acquire(root)?;
    let journal = root.join(FOLDER).join(JOURNAL);
    if files::exists(&journal)? && Journal::open_existing(&journal)?.pending()?.is_some() {
        return Err(DeployError::RecoveryRequired);
    }
    Ok(lock)
}

/// Files that GummiHub has in an installation, according to its record.
pub fn managed(root: &Path) -> Result<Vec<ManagedFile>> {
    let folder = root.join(FOLDER);
    let journal = folder.join(JOURNAL);
    if !files::exists(&folder)? || !files::exists(&journal)? {
        return Ok(Vec::new());
    }
    files::require_real_folder(&folder)?;
    Ok(Journal::open_existing(&journal)?.managed()?)
}

/// What should be deployed and how to settle the conflicts already shown to the user.
pub struct Request<'a> {
    pub files: &'a [DesiredFile],
    /// Folders and files the game adapter allows writing to.
    pub allowed: &'a [RelativePath],
    pub resolutions: &'a BTreeMap<RelativePath, Resolution>,
}

/// Exclusive access to an installation. Released on drop or when the process dies.
pub struct Deployment {
    root: PathBuf,
    journal: Journal,
    lock: InstallationLock,
}

impl Deployment {
    pub fn open(root: &Path) -> Result<Self> {
        let lock = InstallationLock::acquire(root)?;
        let folder = root.join(FOLDER);
        for name in [STAGING, BACKUP, PRESERVED] {
            let path = folder.join(name);
            files::at(&path, fs::create_dir_all(&path))?;
            files::require_real_folder(&path)?;
        }
        Ok(Self {
            root: root.to_owned(),
            journal: Journal::open(&folder.join(JOURNAL))?,
            lock,
        })
    }

    /// Starts managing files that are already in the installation with that content, so that
    /// later plans can move or remove them. The caller must have its own copy of them.
    /// Returns how many of the files are managed now.
    pub fn adopt(&mut self, files: &[(RelativePath, Content)]) -> Result<usize> {
        if self.journal.pending()?.is_some() {
            return Err(DeployError::RecoveryRequired);
        }
        let mut managed = self.journal.managed()?;
        let known = managed.len();
        let mut count = 0;
        for (path, content) in files {
            if managed.iter().any(|file| file.path == *path) {
                count += 1;
            } else if files::observe(&self.root, path)? == Observed::File(*content) {
                count += 1;
                managed.push(ManagedFile {
                    path: path.clone(),
                    content: *content,
                    original: None,
                });
            }
        }
        if managed.len() > known {
            let operation = self.journal.begin(|_| Vec::new(), &[])?;
            self.journal.commit(&operation, &managed, &[])?;
        }
        Ok(count)
    }

    /// Keeps the installation as it is after the last change, without a gap for others.
    pub fn into_lock(self) -> InstallationLock {
        self.lock
    }

    /// Reads and hashes the affected files, but changes nothing.
    pub fn plan(&self, request: &Request<'_>) -> Result<Plan> {
        self.inspect(request).map(|(plan, _)| plan)
    }

    fn inspect(&self, request: &Request<'_>) -> Result<(Plan, Vec<ManagedFile>)> {
        if self.journal.pending()?.is_some() {
            return Err(DeployError::RecoveryRequired);
        }
        let own_folder = RelativePath::parse(FOLDER).ok();
        for file in request.files {
            let allowed = request
                .allowed
                .iter()
                .any(|root| file.path == *root || file.path.is_inside(root));
            let own = own_folder
                .as_ref()
                .is_some_and(|own| file.path.is_inside(own));
            if !allowed || own {
                return Err(DeployError::NotAllowed(file.path.clone()));
            }
        }
        let mut managed = self.journal.managed()?;
        let wanted: BTreeSet<_> = request.files.iter().map(|file| &file.path).collect();
        for file in &mut managed {
            // Only the backups that may return to the game are worth reading whole.
            if let Some(original) = &mut file.original
                && !wanted.contains(&file.path)
            {
                original.backup_available =
                    files::holds(&self.own(&original.backup), original.content)?;
            }
        }
        let mut observed: BTreeMap<RelativePath, Observed> = BTreeMap::new();
        for path in request
            .files
            .iter()
            .map(|file| &file.path)
            .chain(managed.iter().map(|file| &file.path))
        {
            if !observed.contains_key(path) {
                observed.insert(path.clone(), files::observe(&self.root, path)?);
            }
        }
        let plan = gummi_core::plan(request.files, &managed, &observed, request.resolutions)?;
        Ok((plan, managed))
    }

    /// Carries out a plan the user has seen. `ready` is asked again right before files move.
    /// On error the installation is back in its previous state, except for `RollbackFailed`.
    pub fn apply(
        &mut self,
        request: &Request<'_>,
        shown: &Plan,
        ready: &dyn Fn() -> std::result::Result<(), Blocker>,
    ) -> Result<()> {
        ready()?;
        let (plan, managed) = self.inspect(request)?;
        if plan != *shown {
            return Err(DeployError::PlanChanged);
        }
        if !plan.conflicts.is_empty() {
            return Err(DeployError::Conflicts);
        }
        if plan.changes.is_empty() {
            return Ok(());
        }
        self.clear_staging()?;
        self.require_space(plan.bytes_to_copy)?;
        let prepared = self.stage(request.files, &plan).and_then(|staged| {
            ready()?;
            Ok((staged, self.missing_folders(&plan)?))
        });
        let (staged, new_folders) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                let _ = self.clear_staging();
                return Err(error);
            }
        };
        checkpoint();
        let mut outcome = Outcome::default();
        let operation = self.journal.begin(
            |id| {
                outcome = resolve(&plan, managed, &staged, id);
                std::mem::take(&mut outcome.steps)
            },
            &new_folders,
        )?;
        checkpoint();

        let placed = self
            .place(&operation, &new_folders)
            .and_then(|()| self.verify(&operation))
            .and_then(|()| {
                checkpoint();
                Ok(self
                    .journal
                    .commit(&operation, &outcome.managed, &outcome.leftovers)?)
            });
        checkpoint();
        if let Err(cause) = placed {
            let rollback = match self.roll_back(&operation, false, &|| Ok(())) {
                Ok(Recovery::Restored) => return Err(cause),
                Ok(Recovery::Conflicts(_)) => DeployError::Conflicts,
                Err(error) => error,
            };
            return Err(DeployError::RollbackFailed {
                cause: Box::new(cause),
                rollback: Box::new(rollback),
            });
        }
        self.tidy();
        Ok(())
    }

    fn require_space(&self, bytes: u64) -> Result<()> {
        let available = files::at(&self.root, fs4::available_space(&self.root))?;
        let required = bytes.saturating_add(SPACE_MARGIN);
        if bytes > 0 && available < required {
            return Err(DeployError::NoSpace {
                required,
                available,
            });
        }
        Ok(())
    }

    /// Copies new content next to the game and checks it, before anything is announced.
    fn stage(
        &self,
        desired: &[DesiredFile],
        plan: &Plan,
    ) -> Result<BTreeMap<RelativePath, String>> {
        let sources: BTreeMap<_, _> = desired.iter().map(|file| (&file.path, file)).collect();
        let mut staged = BTreeMap::new();
        for change in &plan.changes {
            if let ChangeKind::Add { after }
            | ChangeKind::Replace { after, .. }
            | ChangeKind::Update { after, .. } = change.kind
                && let Some(file) = sources.get(&change.path)
            {
                let name = format!("{STAGING}\\{}", staged.len());
                checkpoint();
                let staged_file = self.own(&name);
                // A second name for the same data costs nothing. The first one disappears or
                // changes in this same operation, and the result is verified at the end.
                let reused = plan.reused.get(&change.path);
                let linked = reused.is_some_and(|existing| {
                    fs::hard_link(existing.under(&self.root), &staged_file).is_ok()
                });
                if !linked {
                    if reused.is_some() {
                        // The plan did not count it. Drives in exFAT have no links.
                        self.require_space(after.size)?;
                    }
                    files::copy_checked(&file.source, &staged_file, after)?;
                }
                staged.insert(change.path.clone(), name);
            }
        }
        Ok(staged)
    }

    fn missing_folders(&self, plan: &Plan) -> Result<Vec<RelativePath>> {
        let mut missing = BTreeSet::new();
        for change in &plan.changes {
            if matches!(
                change.kind,
                ChangeKind::Remove { .. } | ChangeKind::Release { .. }
            ) {
                continue;
            }
            for parent in change.path.parents() {
                if !files::exists(&self.root.join(parent))?
                    && let Ok(parent) = RelativePath::parse(parent)
                {
                    missing.insert(parent);
                }
            }
        }
        // Ordered, so a folder always comes before the ones inside it.
        Ok(missing.into_iter().collect())
    }

    fn place(&self, operation: &Operation, new_folders: &[RelativePath]) -> Result<()> {
        for folder in new_folders {
            checkpoint();
            let path = folder.under(&self.root);
            match fs::create_dir(&path) {
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                result => files::at(&path, result)?,
            }
        }
        for step in &operation.steps {
            let target = step.path.under(&self.root);
            if let (Some(before), Some(undo)) = (step.before, &step.undo) {
                let undo = self.own(undo);
                checkpoint();
                files::move_new(&target, &undo)?;
                // Checked after the move: nobody else writes in our folder.
                if fingerprint(&undo)? != before {
                    return Err(DeployError::Interfered(target));
                }
            }
            if let Some(source) = &step.source {
                checkpoint();
                files::move_new(&self.own(source), &target)?;
            }
        }
        Ok(())
    }

    fn verify(&self, operation: &Operation) -> Result<()> {
        for step in &operation.steps {
            let expected = step.after.map_or(Observed::Absent, Observed::File);
            if files::observe(&self.root, &step.path)? != expected {
                return Err(DeployError::Interfered(step.path.under(&self.root)));
            }
            // Pushes the renames to disk before the journal forgets how to undo them.
            let moved = [
                step.after.map(|_| step.path.under(&self.root)),
                step.undo.as_deref().map(|undo| self.own(undo)),
            ];
            moved.iter().flatten().for_each(|path| files::flush(path));
        }
        Ok(())
    }

    /// Removes what is no longer needed. Failing here is harmless: it is retried next time.
    fn tidy(&self) {
        for leftover in self.journal.leftovers().unwrap_or_default() {
            checkpoint();
            let path = self.own(&leftover.name);
            let done = match &leftover.preserve_as {
                Some(name) => files::move_new(&path, &self.own(name)).is_ok(),
                None => fs::remove_file(&path).is_ok(),
            };
            if done || files::exists(&path).is_ok_and(|exists| !exists) {
                let _ = self.journal.forget_leftover(&leftover.name);
            }
        }
        for folder in self.journal.created_folders().unwrap_or_default() {
            checkpoint();
            if files::remove_empty_folder(&self.root, &folder).is_ok_and(|done| done) {
                let _ = self.journal.forget_folder(&folder);
            }
        }
        let _ = self.clear_staging();
    }

    fn clear_staging(&self) -> Result<()> {
        let staging = self.own(STAGING);
        for entry in files::at(&staging, fs::read_dir(&staging))? {
            let path = files::at(&staging, entry)?.path();
            files::at(&path, fs::remove_file(&path))?;
        }
        Ok(())
    }

    fn own(&self, name: &str) -> PathBuf {
        self.root.join(FOLDER).join(name)
    }
}

#[derive(Default)]
struct Outcome {
    steps: Vec<Step>,
    managed: Vec<ManagedFile>,
    leftovers: Vec<Leftover>,
}

/// Turns a plan into file moves and into the record that will be true once they are done.
fn resolve(
    plan: &Plan,
    managed: Vec<ManagedFile>,
    staged: &BTreeMap<RelativePath, String>,
    operation: i64,
) -> Outcome {
    let mut managed: BTreeMap<_, _> = managed
        .into_iter()
        .map(|file| (file.path.clone(), file))
        .collect();
    let mut outcome = Outcome::default();
    for (index, change) in plan.changes.iter().enumerate() {
        let path = &change.path;
        let undo = format!("{BACKUP}\\{operation}-{index}");
        let previous = managed.remove(path);
        let previous_content = previous.as_ref().map(|file| file.content);
        let original = previous.and_then(|file| file.original);
        let source = staged.get(path).cloned();
        let preserve_as = |suffix: &str| {
            Some(format!(
                "{PRESERVED}\\{operation}-{index}{suffix}-{}",
                path.file_name()
            ))
        };

        let (before, after, source, next_original) = match change.kind {
            ChangeKind::Add { after } => (None, Some(after), source, None),
            ChangeKind::Replace { before, after } => {
                // An older original gives way to the newer version the user had.
                if let Some(older) = original {
                    outcome.leftovers.push(Leftover {
                        name: older.backup,
                        preserve_as: if older.content == before {
                            None
                        } else {
                            preserve_as("-original")
                        },
                    });
                }
                let next = Original {
                    content: before,
                    backup: undo.clone(),
                    backup_available: true,
                };
                (Some(before), Some(after), source, Some(next))
            }
            ChangeKind::Update { before, after } => (before, Some(after), source, original),
            ChangeKind::Remove { before } => (Some(before), None, None, None),
            ChangeKind::RestoreOriginal {
                before,
                original: content,
            } => {
                let backup = original.map(|original| original.backup);
                (before, Some(content), backup, None)
            }
            ChangeKind::Adopt { content } => {
                managed.insert(
                    path.clone(),
                    ManagedFile {
                        path: path.clone(),
                        content,
                        original,
                    },
                );
                continue;
            }
            ChangeKind::Release { original_is_back } => {
                if let Some(original) = original {
                    outcome.leftovers.push(Leftover {
                        name: original.backup,
                        preserve_as: if original_is_back {
                            None
                        } else {
                            preserve_as("-original")
                        },
                    });
                }
                continue;
            }
        };
        let is_new_backup = matches!(change.kind, ChangeKind::Replace { .. });
        if before.is_some() && !is_new_backup {
            // GummiHub's own content can be deleted. Anything else belongs to the user.
            outcome.leftovers.push(Leftover {
                name: undo.clone(),
                preserve_as: if before == previous_content {
                    None
                } else {
                    preserve_as("")
                },
            });
        }
        let keeps_managing = !matches!(
            change.kind,
            ChangeKind::Remove { .. } | ChangeKind::RestoreOriginal { .. }
        );
        if let (true, Some(content)) = (keeps_managing, after) {
            managed.insert(
                path.clone(),
                ManagedFile {
                    path: path.clone(),
                    content,
                    original: next_original,
                },
            );
        }
        outcome.steps.push(Step {
            path: path.clone(),
            before,
            after,
            source,
            undo: before.is_some().then_some(undo),
        });
    }
    outcome.managed = managed.into_values().collect();
    outcome
}

/// Marks the points where tests kill the process.
fn checkpoint() {
    #[cfg(test)]
    tests::checkpoint();
}
