//! Copies of saved games. A copy is a normal folder that anyone can open, with a list of what
//! it contains. Restoring one never deletes a saved game and always copies the current ones
//! first. See docs/partidas.md.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::panic))]

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use gummi_core::{Content, RelativePath};
use gummi_storage::{copy_new, fingerprint, holds};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const LIST: &str = "backup.json";
const FILES: &str = "files";
const PARTIAL: &str = ".partial";
/// Added to a saved game while it is being brought back.
const INCOMING: &str = ".gummihub";
const SCHEMA: u32 = 1;
/// Of each account. The ones the user makes are never deleted by GummiHub.
const MAX_AUTOMATIC: usize = 10;

#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("there are no saved games")]
    Nothing,
    #[error("the saved games changed while they were being read")]
    Changed,
    #[error("\"{0}\" is missing or altered in the copy")]
    Damaged(String),
    #[error("that copy no longer exists or cannot be read")]
    NotFound,
    #[error("\"{0}\" is a link")]
    Link(PathBuf),
    /// The copy made just before has all of them as they were.
    #[error("only some of the files came back: {0}")]
    HalfDone(Box<SaveError>),
    #[error("the game may be open")]
    GameOpen,
    #[error("{path}: {error}", path = path.display())]
    Io { path: PathBuf, error: io::Error },
}

type Result<T> = std::result::Result<T, SaveError>;

/// The saved games of one account of this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveFolder {
    pub account: String,
    pub path: PathBuf,
    /// How the names of its files begin. The rest is left alone, because it is of other games.
    pub prefix: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    /// The user asked for it.
    Manual,
    BeforePlaying,
    BeforeRestoring,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backup {
    pub id: String,
    pub account: String,
    pub reason: Reason,
    /// Seconds since 1970.
    pub created_at: u64,
    pub files: Vec<SavedFile>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedFile {
    pub path: RelativePath,
    pub content: Content,
    /// Seconds since 1970, when the game wrote it.
    pub modified: u64,
}

/// What restoring a copy would do to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect {
    pub path: RelativePath,
    /// When the game wrote the one that would come back. `None` if the copy does not have it,
    /// and then the current one stays.
    pub saved: Option<u64>,
    /// When the game wrote the one there is now.
    pub current: Option<u64>,
    pub same: bool,
}

pub struct Preview {
    pub effects: Vec<Effect>,
    /// Identifies the saved games there were when this was shown.
    pub state: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Document {
    schema: u32,
    account: String,
    reason: Reason,
    created_at: u64,
    files: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    path: String,
    size: u64,
    sha256: String,
    modified: u64,
}

pub struct Backups {
    root: PathBuf,
}

impl Backups {
    /// Creates nothing until there is something to copy.
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Newest first. A folder that is not a complete copy is left out and left alone.
    pub fn list(&self) -> Result<Vec<Backup>> {
        let entries = match fs::read_dir(&self.root) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            entries => at(&self.root, entries)?,
        };
        let mut found = Vec::new();
        for entry in entries {
            let name = at(&self.root, entry)?.file_name();
            if let Some(backup) = name.to_str().and_then(|id| self.read(id)) {
                found.push(backup);
            }
        }
        found.sort_by(|a, b| (b.created_at, &b.id).cmp(&(a.created_at, &a.id)));
        Ok(found)
    }

    /// Copies the saved games, unless the newest copy already has exactly these. Returns
    /// `None` in that case.
    pub fn create(&self, folder: &SaveFolder, reason: Reason) -> Result<Option<Backup>> {
        self.create_beside(folder, reason, None)
    }

    /// `needed` is a copy that must not expire now.
    fn create_beside(
        &self,
        folder: &SaveFolder,
        reason: Reason,
        needed: Option<&str>,
    ) -> Result<Option<Backup>> {
        let current = self.scan(folder)?;
        if current.is_empty() {
            return Err(SaveError::Nothing);
        }
        let list = self.list()?;
        let newest = list.iter().find(|b| b.account == folder.account);
        // An automatic copy expires, so it is not enough for someone who asks for one.
        if let Some(newest) = newest
            && (reason != Reason::Manual || newest.reason == Reason::Manual)
            && contents(&newest.files) == contents(&current)
            && self.verify(newest).is_ok()
        {
            return Ok(None);
        }
        let created_at = now();
        let mut id = created_at.to_string();
        for attempt in 2u32.. {
            if !at(&self.root, self.root.join(&id).try_exists())? {
                break;
            }
            id = format!("{created_at}-{attempt}");
        }
        let partial = self.root.join(format!("{id}{PARTIAL}"));
        let backup = Backup {
            id,
            account: folder.account.clone(),
            reason,
            created_at,
            files: current,
        };
        if let Err(error) = self.write(&backup, folder, &partial) {
            // Only holds copies made just now.
            let _ = fs::remove_dir_all(&partial);
            return Err(error);
        }
        if reason != Reason::Manual {
            let old = list
                .iter()
                .filter(|b| b.account == folder.account && b.reason != Reason::Manual)
                .skip(MAX_AUTOMATIC - 1);
            for old in old.filter(|b| Some(b.id.as_str()) != needed) {
                // One that cannot be deleted now will be the next time.
                let _ = self.remove(&old.id);
            }
        }
        Ok(Some(backup))
    }

    fn write(&self, backup: &Backup, folder: &SaveFolder, partial: &Path) -> Result<()> {
        for file in &backup.files {
            let (from, to) = (
                file.path.under(&folder.path),
                file.path.under(&partial.join(FILES)),
            );
            if let Some(parent) = to.parent() {
                at(parent, fs::create_dir_all(parent))?;
            }
            let limit = file.content.size.saturating_add(1);
            let copied = at(&from, copy_new(&from, &to, limit))?;
            if copied != file.content || !at(&to, holds(&to, file.content))? {
                return Err(SaveError::Changed);
            }
        }
        // The game or Steam may have written one while the others were being copied.
        if contents(&scan(folder)?) != contents(&backup.files) {
            return Err(SaveError::Changed);
        }
        let document = Document {
            schema: SCHEMA,
            account: backup.account.clone(),
            reason: backup.reason,
            created_at: backup.created_at,
            files: backup
                .files
                .iter()
                .map(|file| Entry {
                    path: file.path.to_string(),
                    size: file.content.size,
                    sha256: hex(&file.content.sha256),
                    modified: file.modified,
                })
                .collect(),
        };
        let list = partial.join(LIST);
        let text = serde_json::to_vec_pretty(&document).map_err(io::Error::from);
        at(&list, text.and_then(|text| fs::write(&list, text)))?;
        // Last and in one step: a folder with its final name is a complete copy.
        at(partial, fs::rename(partial, self.root.join(&backup.id)))
    }

    pub fn find(&self, id: &str) -> Result<Backup> {
        self.read(id).ok_or(SaveError::NotFound)
    }

    fn read(&self, id: &str) -> Option<Backup> {
        // It can come from the interface and is about to be part of a path.
        let valid = id.bytes().all(|b| b.is_ascii_digit() || b == b'-') && !id.is_empty();
        if !valid {
            return None;
        }
        let text = fs::read(self.root.join(id).join(LIST)).ok()?;
        let document: Document = serde_json::from_slice(&text).ok()?;
        if document.schema != SCHEMA {
            return None;
        }
        let files = document.files.into_iter().map(|entry| {
            Some(SavedFile {
                path: RelativePath::parse(&entry.path).ok()?,
                content: Content {
                    size: entry.size,
                    sha256: parse_hex(&entry.sha256)?,
                },
                modified: entry.modified,
            })
        });
        Some(Backup {
            id: id.to_owned(),
            account: document.account,
            reason: document.reason,
            created_at: document.created_at,
            files: files.collect::<Option<_>>()?,
        })
    }

    /// Reads the whole copy and compares it with its list.
    pub fn verify(&self, backup: &Backup) -> Result<()> {
        for file in &backup.files {
            let path = self.file(backup, &file.path);
            if !at(&path, holds(&path, file.content))? {
                return Err(SaveError::Damaged(file.path.to_string()));
            }
        }
        Ok(())
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        let backup = self.find(id)?;
        let folder = self.root.join(&backup.id);
        // Out of the list first, so half a copy is never offered.
        let doomed = self.root.join(format!("{id}{PARTIAL}"));
        at(&folder, fs::rename(&folder, &doomed))?;
        at(&doomed, fs::remove_dir_all(&doomed))
    }

    pub fn preview(&self, backup: &Backup, folder: &SaveFolder) -> Result<Preview> {
        self.verify(backup)?;
        let current = self.scan(folder)?;
        let now: BTreeMap<_, _> = current.iter().map(|file| (&file.path, file)).collect();
        let then: BTreeMap<_, _> = backup.files.iter().map(|file| (&file.path, file)).collect();
        let mut paths: Vec<_> = now.keys().chain(then.keys()).copied().collect();
        paths.sort();
        paths.dedup();
        let effects = paths
            .into_iter()
            .map(|path| {
                let (saved, current) = (then.get(path), now.get(path));
                Effect {
                    path: path.clone(),
                    saved: saved.map(|file| file.modified),
                    current: current.map(|file| file.modified),
                    same: saved.map(|file| file.content) == current.map(|file| file.content),
                }
            })
            .collect();
        Ok(Preview {
            effects,
            state: state(&current),
        })
    }

    /// Brings back the saved games of a copy. `seen` is the state in the preview the user
    /// accepted: if the game has saved since then, nothing is touched. Returns the copy of
    /// what there was, if it was not already in another one.
    pub fn restore(
        &self,
        backup: &Backup,
        folder: &SaveFolder,
        seen: &str,
        ready: &dyn Fn() -> bool,
    ) -> Result<Option<Backup>> {
        if !ready() {
            return Err(SaveError::GameOpen);
        }
        self.verify(backup)?;
        let current = scan(folder)?;
        if state(&current) != seen {
            return Err(SaveError::Changed);
        }
        let changed: Vec<_> = backup
            .files
            .iter()
            .filter(|file| {
                !current
                    .iter()
                    .any(|now| now.path == file.path && now.content == file.content)
            })
            .collect();
        let staged = self.stage(backup, folder, &changed);
        let result = staged.and_then(|staged| {
            let previous = if current.is_empty() {
                None
            } else {
                self.create_beside(folder, Reason::BeforeRestoring, Some(&backup.id))?
            };
            if !ready() {
                return Err(SaveError::GameOpen);
            }
            if state(&scan(folder)?) != seen {
                return Err(SaveError::Changed);
            }
            for (index, (incoming, target)) in staged.iter().enumerate() {
                match at(target, fs::rename(incoming, target)) {
                    Err(error) if index > 0 => return Err(SaveError::HalfDone(Box::new(error))),
                    result => result?,
                }
            }
            Ok(previous)
        });
        if result.is_err() {
            for file in &changed {
                let _ = fs::remove_file(incoming(&file.path.under(&folder.path)));
            }
        }
        result
    }

    /// Leaves each file next to the one it replaces, already checked.
    fn stage(
        &self,
        backup: &Backup,
        folder: &SaveFolder,
        files: &[&SavedFile],
    ) -> Result<Vec<(PathBuf, PathBuf)>> {
        let mut staged = Vec::new();
        for file in files {
            let target = file.path.under(&folder.path);
            if let Some(parent) = target.parent() {
                at(parent, fs::create_dir_all(parent))?;
            }
            let incoming = incoming(&target);
            if at(&incoming, incoming.try_exists())? {
                // Left by an interruption. The name is GummiHub's own.
                at(&incoming, fs::remove_file(&incoming))?;
            }
            let source = self.file(backup, &file.path);
            let limit = file.content.size.saturating_add(1);
            if at(&source, copy_new(&source, &incoming, limit))? != file.content {
                return Err(SaveError::Damaged(file.path.to_string()));
            }
            staged.push((incoming, target));
        }
        Ok(staged)
    }

    /// A restored file is new for Windows, and it keeps that date so that Steam sees the
    /// change. Here it has the one from when the game wrote it.
    fn scan(&self, folder: &SaveFolder) -> Result<Vec<SavedFile>> {
        let mut files = scan(folder)?;
        let copies = self.list()?;
        for file in &mut files {
            let known = copies.iter().flat_map(|copy| &copy.files);
            let same =
                known.filter(|known| known.path == file.path && known.content == file.content);
            if let Some(first) = same.map(|known| known.modified).min() {
                file.modified = file.modified.min(first);
            }
        }
        Ok(files)
    }

    fn file(&self, backup: &Backup, path: &RelativePath) -> PathBuf {
        path.under(&self.root.join(&backup.id).join(FILES))
    }
}

/// Every saved game in the folder, by path. Photos are not saved games and take a lot of room.
fn scan(saves: &SaveFolder) -> Result<Vec<SavedFile>> {
    let root = saves.path.as_path();
    const SKIPPED: [&str; 2] = ["photos", "slideshow"];
    let mut found = Vec::new();
    match fs::symlink_metadata(root) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(found),
        metadata => {
            if !at(root, metadata)?.is_dir() {
                return Err(SaveError::Link(root.to_owned()));
            }
        }
    }
    let mut pending = vec![(root.to_owned(), String::new())];
    while let Some((folder, prefix)) = pending.pop() {
        for entry in at(&folder, fs::read_dir(&folder))? {
            let entry = at(&folder, entry)?;
            let path = entry.path();
            let metadata = at(&path, entry.metadata())?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            // Before anything else, or a link of another game would be in the way.
            if prefix.is_empty() && !name.starts_with(saves.prefix) {
                continue;
            }
            if !metadata.is_file() && SKIPPED.iter().any(|skip| name.eq_ignore_ascii_case(skip)) {
                continue;
            }
            if metadata.is_symlink() {
                return Err(SaveError::Link(path));
            }
            if metadata.is_dir() {
                pending.push((path, format!("{prefix}{name}\\")));
            } else if !name.ends_with(INCOMING)
                && let Ok(relative) = RelativePath::parse(&format!("{prefix}{name}"))
            {
                found.push(SavedFile {
                    path: relative,
                    content: at(&path, fingerprint(&path))?,
                    modified: at(&path, metadata.modified())?
                        .duration_since(UNIX_EPOCH)
                        .map_or(0, |time| time.as_secs()),
                });
            }
        }
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(found)
}

fn contents(files: &[SavedFile]) -> Vec<(&RelativePath, Content)> {
    files
        .iter()
        .map(|file| (&file.path, file.content))
        .collect()
}

fn state(files: &[SavedFile]) -> String {
    let mut hasher = Sha256::new();
    for file in files {
        hasher.update(file.path.as_str());
        hasher.update([0]);
        hasher.update(file.content.sha256);
    }
    hex(&hasher.finalize())
}

fn incoming(target: &Path) -> PathBuf {
    let mut name = target.as_os_str().to_owned();
    name.push(INCOMING);
    name.into()
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn parse_hex(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.is_ascii() {
        return None;
    }
    let mut bytes = [0; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(text.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    Some(bytes)
}

fn at<T>(path: &Path, result: io::Result<T>) -> Result<T> {
    result.map_err(|error| SaveError::Io {
        path: path.to_owned(),
        error,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::FileTimes;
    use std::time::Duration;
    use tempfile::TempDir;

    struct World {
        _dir: TempDir,
        folder: SaveFolder,
        backups: Backups,
    }

    impl World {
        fn new() -> Self {
            let dir = TempDir::new().unwrap();
            let folder = SaveFolder {
                account: "1234".into(),
                path: dir.path().join("ñ/SaveGames"),
                prefix: "",
            };
            let backups = Backups::new(dir.path().join("saves"));
            fs::create_dir_all(folder.path.join("kh3/photos")).unwrap();
            fs::write(folder.path.join("kh3/photos/1.jpg"), "photo").unwrap();
            Self {
                _dir: dir,
                folder,
                backups,
            }
        }

        fn save(&self, slot: &str, text: &str, time: u64) {
            let path = self.folder.path.join("kh3").join(slot);
            fs::write(&path, text).unwrap();
            let time = UNIX_EPOCH + Duration::from_secs(time);
            let file = fs::File::options().write(true).open(&path).unwrap();
            file.set_times(FileTimes::new().set_modified(time)).unwrap();
        }

        fn slot(&self, slot: &str) -> String {
            fs::read_to_string(self.folder.path.join("kh3").join(slot)).unwrap()
        }

        fn back_up(&self, reason: Reason) -> Option<Backup> {
            self.backups.create(&self.folder, reason).unwrap()
        }
    }

    #[test]
    fn a_copy_comes_back_without_losing_what_there_was() {
        let world = World::new();
        assert!(matches!(
            world.backups.create(&world.folder, Reason::Manual),
            Err(SaveError::Nothing)
        ));
        world.save("slot0.bin", "old", 1000);
        let old = world.back_up(Reason::Manual).unwrap();
        assert_eq!(old.files.len(), 1, "photos are left out");
        assert_eq!(world.back_up(Reason::Manual), None);

        world.save("slot0.bin", "new", 2000);
        world.save("slot1.bin", "another", 3000);
        let preview = world.backups.preview(&old, &world.folder).unwrap();
        let times: Vec<_> = preview
            .effects
            .iter()
            .map(|effect| (effect.saved, effect.current, effect.same))
            .collect();
        assert_eq!(
            times,
            [(Some(1000), Some(2000), false), (None, Some(3000), false)]
        );

        // The game saves again after the user has seen the preview.
        world.save("slot0.bin", "newest", 4000);
        let restore =
            |seen: &str, ready: bool| world.backups.restore(&old, &world.folder, seen, &|| ready);
        assert!(matches!(
            restore(&preview.state, true),
            Err(SaveError::Changed)
        ));
        let preview = world.backups.preview(&old, &world.folder).unwrap();
        assert!(matches!(
            restore(&preview.state, false),
            Err(SaveError::GameOpen)
        ));
        assert_eq!(world.slot("slot0.bin"), "newest");

        let previous = restore(&preview.state, true).unwrap().unwrap();
        assert_eq!(world.slot("slot0.bin"), "old");
        assert_eq!(world.slot("slot1.bin"), "another");
        let preview = world.backups.preview(&previous, &world.folder).unwrap();
        let undone = world
            .backups
            .restore(&previous, &world.folder, &preview.state, &|| true);
        undone.unwrap();
        assert_eq!(world.slot("slot0.bin"), "newest");
        // The date is still the one of the game, not the one of the restoration.
        let preview = world.backups.preview(&old, &world.folder).unwrap();
        assert_eq!(preview.effects[0].current, Some(4000));
        let left = fs::read_dir(world.folder.path.join("kh3")).unwrap().count();
        assert_eq!(left, 3, "nothing temporary is left");
    }

    #[test]
    fn altered_copies_are_refused_and_only_automatic_ones_expire() {
        let world = World::new();
        world.save("slot0.bin", "mine", 1);
        let mine = world.back_up(Reason::Manual).unwrap();
        for index in 0..12 {
            world.save("slot0.bin", &format!("game {index}"), 2);
            world.back_up(Reason::BeforePlaying).unwrap();
        }
        let list = world.backups.list().unwrap();
        assert_eq!(list.len(), 11);
        assert!(list.contains(&mine));

        // Failing to restore the oldest one must not make it expire.
        world.save("slot0.bin", "now", 3);
        let oldest = list.iter().rfind(|copy| copy.id != mine.id).unwrap();
        let preview = world.backups.preview(oldest, &world.folder).unwrap();
        let checks = std::cell::Cell::new(0);
        let opened_meanwhile = || {
            checks.set(checks.get() + 1);
            checks.get() == 1
        };
        let failed =
            world
                .backups
                .restore(oldest, &world.folder, &preview.state, &opened_meanwhile);
        assert!(matches!(failed, Err(SaveError::GameOpen)));
        world.backups.verify(oldest).unwrap();
        // The newest copy is automatic, so it does not count as one made by the user.
        let kept = world.back_up(Reason::Manual).unwrap();
        world.backups.remove(&kept.id).unwrap();
        world.backups.remove(&oldest.id).unwrap();

        let file = world.backups.root().join(&mine.id);
        fs::write(file.join("files/kh3/slot0.bin"), "evil").unwrap();
        assert!(matches!(
            world.backups.preview(&mine, &world.folder),
            Err(SaveError::Damaged(_))
        ));
        assert!(world.backups.find("..").is_err());
        world.backups.remove(&mine.id).unwrap();
        assert_eq!(world.backups.list().unwrap().len(), 10);
    }

    #[test]
    fn what_other_games_keep_in_the_same_folder_is_left_alone() {
        let dir = TempDir::new().unwrap();
        let folder = SaveFolder {
            account: "1234".into(),
            path: dir.path().join("Steam/1234"),
            prefix: "KHII",
        };
        fs::create_dir_all(&folder.path).unwrap();
        let place = |name: &str| folder.path.join(name);
        for name in ["KHIIFM_WW.png", "KHFM_WW.png", "config1525.dat"] {
            fs::write(place(name), "old").unwrap();
        }
        let backups = Backups::new(dir.path().join("saves"));
        let copy = backups.create(&folder, Reason::Manual).unwrap().unwrap();
        assert_eq!(copy.files.len(), 1);
        for name in ["KHIIFM_WW.png", "KHFM_WW.png"] {
            fs::write(place(name), "newer").unwrap();
        }
        let preview = backups.preview(&copy, &folder).unwrap();
        assert_eq!(preview.effects.len(), 1);
        let restored = backups.restore(&copy, &folder, &preview.state, &|| true);
        restored.unwrap();
        assert_eq!(fs::read_to_string(place("KHIIFM_WW.png")).unwrap(), "old");
        assert_eq!(fs::read_to_string(place("KHFM_WW.png")).unwrap(), "newer");
    }
}
