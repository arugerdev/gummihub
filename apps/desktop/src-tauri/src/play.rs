use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use gummi_core::{
    Blocker, ChangeKind, DesiredFile, GameSession, InstallState, Mod, ModId, ModVersion, Profile,
    RelativePath, Resolution, RestoreReason, Role, Slot,
};
use gummi_deployment::{DeployError, Deployment, InstallationLock, Recovery, Request, hold_still};
use gummi_games::{Adapter, adapter};
use gummi_library::{Library, LibraryError, Originals};
use gummi_storage::SettingsStore;
use serde::Deserialize;
use tauri::State;

use crate::SettingsFile;
use crate::commands::{CommandResult, detect, in_background, load_settings, overview};
use crate::friends;
use crate::mods::{ProblemView, is_installed, name_of, open_library, respect_settings};
use crate::saves::{SavePlaces, copy_before_playing};
use crate::straight;
use crate::view::{ConflictView, PlayOutcome, RecoveryOutcome, blocker_name, session_name};

/// How long the interface waits before explaining that Steam may need attention.
const LAUNCH_PATIENCE: Duration = Duration::from_secs(60);
/// The first launch installs prerequisites and can wait for a permission prompt.
const PENDING_LIMIT: Duration = Duration::from_secs(15 * 60);
/// Steam was told to open the game and it has not been seen yet.
pub const LAUNCH_PENDING: &str = "launchPending";
const LAUNCH_POLL: Duration = Duration::from_secs(1);

#[tauri::command]
pub async fn game_session(file: State<'_, SettingsFile>) -> CommandResult<&'static str> {
    let path = file.0.clone();
    in_background(move || {
        let game = load_settings(&path).unwrap_or_default().game;
        Ok(session_name(adapter(game).steam().session()))
    })
    .await
}

/// What the user wants in the game and the answers they have already given.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayRequest {
    /// The active profile, or the game without GummiHub's mods.
    with_mods: bool,
    /// False only changes the installation.
    launch: bool,
    accept_unverified: bool,
    accept_external: bool,
    accept_no_copy: bool,
    /// Answers to the conflicts the user has seen, including those of previous rounds.
    conflicts: Vec<ConflictAnswer>,
    /// The user says that Steam is no longer opening the game.
    launch_cancelled: bool,
}

/// The path is compared with the planned ones, never used to write.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConflictAnswer {
    path: String,
    keep: bool,
}

#[tauri::command]
pub async fn play(
    file: State<'_, SettingsFile>,
    places: State<'_, SavePlaces>,
    request: PlayRequest,
) -> CommandResult<PlayOutcome> {
    let (path, places) = (file.0.clone(), places.inner().clone());
    in_background(move || prepare_and_launch(&path, &places, &request)).await
}

fn prepare_and_launch(
    settings_file: &Path,
    places: &SavePlaces,
    request: &PlayRequest,
) -> CommandResult<PlayOutcome> {
    let settings = load_settings(settings_file).unwrap_or_default();
    let detection = detect(&settings);
    let Some(folder) = &detection.folder else {
        return Ok(PlayOutcome::Refused);
    };
    let game = adapter(settings.game);
    let client = game.steam().launcher(&detection);
    let can_change = match detection.state {
        InstallState::Ready { .. } | InstallState::UnverifiedVersion { .. } => true,
        // Taking mods out is safe even if the game cannot be used now.
        InstallState::UpdatePending { .. }
        | InstallState::UnknownToPlatform
        | InstallState::Downloading(_)
        | InstallState::Damaged { .. }
        | InstallState::NotTheGame { .. }
        | InstallState::Unreadable { .. } => !request.with_mods,
        _ => false,
    };
    if !can_change || (request.launch && client.is_none()) {
        return Ok(PlayOutcome::Refused);
    }

    let mut answers: BTreeMap<_, _> = request
        .conflicts
        .iter()
        .filter_map(|answer| {
            let resolution = if answer.keep {
                Resolution::KeepExternal
            } else {
                Resolution::Proceed
            };
            Some((RelativePath::parse(&answer.path).ok()?, resolution))
        })
        .collect();
    let mut mods = Vec::new();
    let mut desired = Vec::new();
    let mut library = None;
    if request.with_mods {
        let mut opened = match open_library(settings_file) {
            Ok(library) => library,
            Err(failure) => return Ok(PlayOutcome::LibraryUnavailable { failure }),
        };
        match wanted(game, folder, &mut opened, &answers) {
            Ok(files) => desired = files,
            Err(LibraryError::Incomplete(mods)) => {
                return Ok(PlayOutcome::ProfileIncomplete { mods });
            }
            Err(LibraryError::CannotMix { name, error }) => {
                let detail = error.to_string();
                return Ok(PlayOutcome::CannotMix { name, detail });
            }
            Err(LibraryError::Damaged(name)) => return Ok(PlayOutcome::ModDamaged { name }),
            Err(LibraryError::NotAllowed(mods)) => {
                return Ok(PlayOutcome::ConsentRequired { mods });
            }
            Err(LibraryError::Problems(problems)) => {
                let mods = opened.catalog.mods().map_err(|error| error.to_string())?;
                let problems = problems.into_iter().map(|p| ProblemView::new(p, &mods));
                return Ok(PlayOutcome::Incompatible {
                    problems: problems.collect(),
                });
            }
            Err(error) => return Err(error.to_string()),
        }
        mods = opened.catalog.mods().map_err(|error| error.to_string())?;
        library = Some(opened);
    }
    if !is_launch_pending() && game.steam().session() == GameSession::Idle {
        straight::withdraw(game, folder).map_err(|error| error.to_string())?;
    }
    let record = match gummi_deployment::managed(folder) {
        Ok(record) => record,
        Err(error) => return Err(error.to_string()),
    };
    let settled = respect_settings(game, folder, &record, desired, &answers)
        .map_err(|error| error.to_string())?;
    let desired = settled.desired;
    answers.extend(settled.resolutions);
    let installed = is_installed(game, folder, &settled.record, &desired);

    if !request.with_mods && request.launch && !request.accept_external {
        let own: Vec<_> = record.iter().map(|file| file.path.clone()).collect();
        let external = game
            .unrecognised_files(folder, &own)
            .map_err(|error| error.to_string())?;
        if !external.is_empty() {
            let files = external.iter().map(|f| f.display().to_string()).collect();
            return Ok(PlayOutcome::ExternalFiles { files });
        }
    }
    if request.with_mods && request.launch && !request.accept_external {
        // What was asleep next to UE4SS runs too as soon as UE4SS is there.
        let own: Vec<_> = record
            .iter()
            .map(|file| &file.path)
            .chain(desired.iter().map(|file| &file.path))
            .cloned()
            .collect();
        let files = game
            .unlisted_code(folder, &own)
            .map_err(|error| error.to_string())?;
        if !files.is_empty() && desired.iter().any(|file| game.is_loader(&file.path)) {
            let files = files.iter().map(|f| f.display().to_string()).collect();
            return Ok(PlayOutcome::ExternalFiles { files });
        }
    }
    if let InstallState::UnverifiedVersion { build } = detection.state
        && (request.launch || !installed)
        && !desired.is_empty()
        && (build.is_none() || settings.accepted_build != build)
    {
        if !request.accept_unverified {
            return Ok(PlayOutcome::UnverifiedVersion);
        }
        if let Some(build) = build {
            SettingsStore::open(settings_file)
                .and_then(|store| store.accept_build(settings.game, build))
                .map_err(|error| error.to_string())?;
        }
    }
    if request.launch && is_active(game.steam().session()) {
        return Ok(PlayOutcome::Blocked {
            reason: blocker_name(Blocker::GameActive),
        });
    }

    if request.with_mods && request.launch && !desired.is_empty() && !request.accept_no_copy {
        // The state of the game is known and nothing has changed yet.
        if let Err(failure) = copy_before_playing(places, settings.game) {
            return Ok(PlayOutcome::SavesNotCopied { failure });
        }
    }

    let mut pending = pending();
    if request.launch_cancelled && game.steam().session() == GameSession::Idle {
        *pending = None;
    }
    if pending.is_some() && !installed {
        // Steam may be about to open the game with the files as they are.
        return Ok(PlayOutcome::Blocked {
            reason: LAUNCH_PENDING,
        });
    }
    let lock = if pending.is_some() {
        None
    } else if installed {
        match hold_still(folder) {
            Ok(lock) => Some(lock),
            // Without permission to write here, nobody using this account can deploy.
            Err(DeployError::Io { error, .. })
                if error.kind() == io::ErrorKind::PermissionDenied =>
            {
                None
            }
            Err(error) => return explain(error, &mods, &desired),
        }
    } else {
        let ready = || Blocker::check(game.steam().session(), &detect(&settings).state);
        match change(game, folder, &desired, &answers, &ready) {
            Ok(Changed::Done(lock)) => Some(lock),
            Ok(Changed::Conflicts(files)) => return Ok(PlayOutcome::Conflicts { files }),
            Err(error) => return explain(error, &mods, &desired),
        }
    };
    if let Some(library) = &mut library {
        // The game already has the mods, so failing to remember it is not worth stopping.
        let _ = library.catalog.active_profile().and_then(|profile| {
            library
                .catalog
                .save_restore_point(profile, RestoreReason::Applied)
        });
    }
    let wants_friends = library.as_ref().is_some_and(|library| {
        let id = library.catalog.active_profile().map_err(LibraryError::from);
        id.and_then(|id| library.profile(id))
            .is_ok_and(|profile| friends::are_wanted(library, &profile))
    });
    if !wants_friends {
        friends::take_back(folder);
    }
    let profile = library.and_then(|library| library.catalog.active_profile().ok());
    let Some(client) = client.filter(|_| request.launch) else {
        return Ok(PlayOutcome::Applied);
    };
    launch(game, client, folder, &mut pending, lock)?;
    if wants_friends {
        friends::hand_over(settings_file, folder);
    }
    drop(pending);
    let outcome = wait_until_seen();
    if let (PlayOutcome::Started, Some(profile)) = (&outcome, profile)
        && let Ok(mut library) = open_library(settings_file)
    {
        // It is only shown. The game is already open.
        let _ = library.catalog.mark_played(profile);
    }
    Ok(outcome)
}

/// The files of the active profile. A mod whose place the user left to someone else's file is
/// turned off, or the same question would come back every time.
fn wanted(
    game: &dyn Adapter,
    folder: &Path,
    library: &mut Library,
    answers: &BTreeMap<RelativePath, Resolution>,
) -> Result<Vec<DesiredFile>, LibraryError> {
    let id = library.catalog.active_profile()?;
    let profile = library.profile(id)?;
    let mods = library.catalog.mods()?;
    let kept = answers
        .iter()
        .filter(|(_, answer)| **answer == Resolution::KeepExternal);
    let mut left = BTreeSet::new();
    for (path, _) in kept {
        left.extend(owners_of(game, library, path, &mods, &profile)?);
    }
    for mod_id in left {
        library.catalog.set_enabled(id, mod_id, false)?;
    }
    let originals = Originals::new(game.originals(folder));
    library.desired_files(&library.profile(id)?, &originals, |slot| {
        game.destination(slot)
    })
}

/// The enabled mods that have a file in that place. Without the loader, those with code
/// cannot stay either.
fn owners_of(
    game: &dyn Adapter,
    library: &Library,
    path: &RelativePath,
    mods: &[Mod],
    profile: &Profile,
) -> Result<Vec<ModId>, LibraryError> {
    let used = |owner: &Mod| {
        let entry = profile.enabled().find(|entry| entry.mod_id == owner.id)?;
        let version = owner.versions.iter().find(|v| v.id == entry.version)?;
        Some((owner.id, owner.name.clone(), version.clone()))
    };
    let mut enabled: Vec<_> = mods.iter().filter_map(used).collect();
    for (.., version) in &mut enabled {
        let mixtures = library.mixture_files(version)?;
        version.files.extend(mixtures);
    }
    // A PAK can have the rank its mod had when it was installed.
    let of_pak = game.mod_at(path);
    let is_owner = |(id, name, version): &(ModId, String, ModVersion)| {
        let files = version.files.iter();
        let mut places = files
            .filter(|f| f.place.role != Role::Recipe)
            .filter_map(|file| {
                let slot = Slot {
                    rank: 0,
                    mod_id: *id,
                    name,
                    file,
                    part: 0,
                };
                game.destination(&slot).ok()
            });
        of_pak == Some(*id)
            || places.any(|place| place == *path)
            || (game.is_start_list(path) && version.has(Role::Loader))
    };
    let mut owners: Vec<_> = enabled.iter().filter(|item| is_owner(item)).collect();
    if owners.iter().any(|(.., version)| version.has(Role::Loader)) {
        owners = enabled.iter().filter(|(.., v)| v.needs_loader()).collect();
    }
    Ok(owners.into_iter().map(|(id, ..)| *id).collect())
}

enum Changed {
    Done(InstallationLock),
    Conflicts(Vec<ConflictView>),
}

fn change(
    game: &dyn Adapter,
    folder: &Path,
    desired: &[DesiredFile],
    resolutions: &BTreeMap<RelativePath, Resolution>,
    ready: &dyn Fn() -> Result<(), Blocker>,
) -> Result<Changed, DeployError> {
    ready()?;
    let allowed = game.allowed_places().unwrap_or_default();
    let request = Request {
        files: desired,
        allowed: &allowed,
        resolutions,
    };
    let mut deployment = Deployment::open(folder)?;
    let plan = deployment.plan(&request)?;
    let mut conflicts: Vec<_> = plan.conflicts.iter().map(ConflictView::from).collect();
    // The engine would keep a copy, but nobody expects someone else's file in the places of
    // GummiHub, so it is not replaced without asking.
    conflicts.extend(plan.changes.iter().filter_map(|change| {
        let asked = resolutions.contains_key(&change.path);
        (matches!(change.kind, ChangeKind::Replace { .. }) && !asked)
            .then(|| ConflictView::unknown(&change.path))
    }));
    if !conflicts.is_empty() {
        return Ok(Changed::Conflicts(conflicts));
    }
    // The same files can already be there, put by hand or because the record was lost. Only
    // now, or answering that they should stay would end up deleting them.
    let present: Vec<_> = desired
        .iter()
        .map(|file| (file.path.clone(), file.content))
        .collect();
    deployment.adopt(&present)?;
    let plan = deployment.plan(&request)?;
    deployment.apply(&request, &plan, ready)?;
    Ok(Changed::Done(deployment.into_lock()))
}

fn explain(
    error: DeployError,
    mods: &[Mod],
    desired: &[DesiredFile],
) -> CommandResult<PlayOutcome> {
    match error {
        DeployError::Busy => Ok(PlayOutcome::Busy),
        DeployError::RecoveryRequired | DeployError::PlanChanged => Ok(PlayOutcome::Refused),
        DeployError::Blocked(blocker) => Ok(PlayOutcome::Blocked {
            reason: blocker_name(blocker),
        }),
        DeployError::NoSpace { required, .. } => Ok(PlayOutcome::NoSpace { required }),
        DeployError::WrongContent(source) => {
            let file = desired.iter().find(|file| file.source == source);
            let name = file.and_then(|file| name_of(mods, file.content));
            Ok(PlayOutcome::ModDamaged {
                name: name.unwrap_or_default().to_owned(),
            })
        }
        error => Err(error.to_string()),
    }
}

/// A launch handed to Steam whose game has not been seen yet. Nothing tells GummiHub what
/// Steam is doing meanwhile, so the installation stays locked for a generous time.
struct PendingLaunch {
    deadline: Instant,
    _lock: Option<InstallationLock>,
}

static PENDING: Mutex<Option<PendingLaunch>> = Mutex::new(None);

fn pending() -> MutexGuard<'static, Option<PendingLaunch>> {
    PENDING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether it is this process that keeps the installation locked.
pub fn is_launch_pending() -> bool {
    pending().is_some()
}

fn launch(
    game: &'static dyn Adapter,
    client: &Path,
    folder: &Path,
    pending: &mut Option<PendingLaunch>,
    lock: Option<InstallationLock>,
) -> CommandResult<()> {
    if !game.steam().launch_past_menu(client, folder) {
        // The menu of the collection would also do.
        let _ = straight::ask(game, folder);
        let launched = game.steam().launch(client);
        launched.map_err(|error| error.to_string())?;
    }
    let deadline = Instant::now() + PENDING_LIMIT;
    match pending {
        // Asked again, for example after cancelling in Steam. The lock is already ours.
        Some(launch) => launch.deadline = deadline,
        None => {
            *pending = Some(PendingLaunch {
                deadline,
                _lock: lock,
            });
            thread::spawn(move || wait_for_session(game));
        }
    }
    Ok(())
}

fn wait_until_seen() -> PlayOutcome {
    let started = Instant::now();
    while started.elapsed() < LAUNCH_PATIENCE {
        thread::sleep(LAUNCH_POLL);
        if !is_launch_pending() {
            return PlayOutcome::Started;
        }
    }
    PlayOutcome::NotSeen
}

/// Releases the lock once other processes can see the session for themselves.
fn wait_for_session(game: &dyn Adapter) {
    loop {
        thread::sleep(LAUNCH_POLL);
        let active = is_active(game.steam().session());
        let mut pending = pending();
        if active
            || pending
                .as_ref()
                .is_none_or(|launch| launch.deadline < Instant::now())
        {
            *pending = None;
            return;
        }
    }
}

fn is_active(session: GameSession) -> bool {
    matches!(session, GameSession::Starting | GameSession::Running)
}

#[tauri::command]
pub async fn recover_installation(
    file: State<'_, SettingsFile>,
    keep_external: bool,
) -> CommandResult<RecoveryOutcome> {
    let path = file.0.clone();
    in_background(move || {
        let settings = load_settings(&path).unwrap_or_default();
        let session = || adapter(settings.game).steam().session();
        let ready = || Blocker::check(session(), &detect(&settings).state);
        let Some(folder) = detect(&settings).folder else {
            return Err("there is no installation to recover".into());
        };
        let result = Deployment::open(&folder)
            .and_then(|mut deployment| deployment.recover(keep_external, &ready));
        match result {
            Ok(Recovery::Restored) => Ok(RecoveryOutcome::Restored {
                overview: Box::new(overview(&path)),
            }),
            Ok(Recovery::Conflicts(files)) => Ok(RecoveryOutcome::Conflicts {
                files: files.iter().map(ToString::to_string).collect(),
            }),
            Err(DeployError::Blocked(blocker)) => Ok(RecoveryOutcome::Blocked {
                reason: blocker_name(blocker),
            }),
            Err(error) => Err(error.to_string()),
        }
    })
    .await
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use gummi_core::Game;
    use std::fs;

    #[test]
    fn asking_about_someone_elses_loader_does_not_take_it_over() {
        let dir = tempfile::tempdir().unwrap();
        let (game, stored) = (dir.path().join("game"), dir.path().join("stored"));
        let binaries = game.join(r"KINGDOM HEARTS III\Binaries\Win64");
        fs::create_dir_all(binaries.join(r"ue4ss\Mods")).unwrap();
        fs::create_dir_all(&stored).unwrap();
        let file = |name: &str, mine: &str, theirs: &str| {
            fs::write(binaries.join(name), theirs).unwrap();
            let source = stored.join(name.replace('\\', "-"));
            fs::write(&source, mine).unwrap();
            DesiredFile {
                path: RelativePath::parse(&format!(r"KINGDOM HEARTS III\Binaries\Win64\{name}"))
                    .unwrap(),
                content: gummi_storage::read_content(&mut mine.as_bytes()).unwrap(),
                source,
            }
        };
        let desired = [
            file("dwmapi.dll", "proxy", "proxy"),
            file(r"ue4ss\Mods\mods.txt", "mine", "theirs"),
        ];
        let rules = adapter(Game::KingdomHearts3);
        let asked = change(rules, &game, &desired, &BTreeMap::new(), &|| Ok(())).unwrap();
        let Changed::Conflicts(files) = asked else {
            unreachable!("someone else's list has to be asked about");
        };
        assert_eq!(files.len(), 1);
        assert!(gummi_deployment::managed(&game).unwrap().is_empty());

        // They stay, so the loader is off and nothing is wanted.
        let answers = BTreeMap::from([(desired[1].path.clone(), Resolution::KeepExternal)]);
        change(rules, &game, &[], &answers, &|| Ok(())).unwrap();
        assert_eq!(fs::read(binaries.join("dwmapi.dll")).unwrap(), b"proxy");
        let list = binaries.join(r"ue4ss\Mods\mods.txt");
        assert_eq!(fs::read(list).unwrap(), b"theirs");
    }
}
