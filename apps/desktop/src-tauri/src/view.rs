//! What the interface receives. Mirrored by hand in `src/ipc.ts`.
//! Paths become display text here and are never accepted back from the interface.

use std::path::{Path, PathBuf};

use gummi_core::{
    Blocker, BuildId, Conflict, ConflictKind, Detection, DownloadProgress, Game, GameSession,
    InstallState, Language, LocationSource, RelativePath, SteamStatus,
};
use gummi_deployment::Status;
use gummi_games::adapter;
use gummi_storage::StorageError;
use serde::Serialize;

use crate::appearance::Preferences;
use crate::mods::{Failure, ProblemView};
use crate::play::is_launch_pending;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    language: &'static str,
    /// Which game all of it is about.
    game: &'static str,
    preferences: Preferences,
    settings_path: String,
    settings_problem: Option<SettingsProblem>,
    steam: Steam,
    location: Location,
    state: State,
    play: Play,
    session: &'static str,
    /// How many mods GummiHub has in the game now.
    installed_mods: usize,
    /// `None` when there is no complete installation to look at.
    unrecognised_files: Option<Vec<String>>,
}

/// Whether the game can be launched now. The installation state explains `NotPlayable`.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Play {
    Available,
    NotPlayable,
    OutsideSteam,
    Busy,
    Interrupted,
    Unreadable { detail: String },
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlayOutcome {
    Started,
    /// Steam took the order but the game has not appeared yet.
    NotSeen,
    /// The installation changed as asked, without opening the game.
    Applied,
    /// Another GummiHub window is using the installation.
    Busy,
    /// The situation is not the one the interface showed.
    Refused,
    Blocked {
        reason: &'static str,
    },
    // From here on nothing has been changed and the user has to decide.
    /// Nobody has tried mods on this build.
    UnverifiedVersion,
    /// Playing without mods would still load these.
    ExternalFiles {
        files: Vec<String>,
    },
    Conflicts {
        files: Vec<ConflictView>,
    },
    ModDamaged {
        name: String,
    },
    /// What it changes inside files of the game does not fit in them.
    CannotMix {
        name: String,
        detail: String,
    },
    /// The profile uses mods that are not in the library.
    ProfileIncomplete {
        mods: Vec<String>,
    },
    /// Some of its mods have code that the user has not accepted.
    ConsentRequired {
        mods: Vec<String>,
    },
    /// Its mods cannot work together.
    Incompatible {
        problems: Vec<ProblemView>,
    },
    /// The copy made before playing with mods failed.
    SavesNotCopied {
        failure: Failure,
    },
    NoSpace {
        required: u64,
    },
    LibraryUnavailable {
        failure: Failure,
    },
}

#[derive(Serialize)]
pub struct ConflictView {
    path: String,
    kind: &'static str,
}

impl ConflictView {
    pub fn unknown(path: &RelativePath) -> Self {
        Self {
            path: path.to_string(),
            kind: "unknown",
        }
    }
}

impl From<&Conflict> for ConflictView {
    fn from(conflict: &Conflict) -> Self {
        Self {
            path: conflict.path.to_string(),
            kind: match conflict.kind {
                ConflictKind::ChangedExternally => "changed",
                ConflictKind::Obstructed => "obstructed",
                ConflictKind::BackupMissing => "backupMissing",
            },
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RecoveryOutcome {
    Restored { overview: Box<Overview> },
    Conflicts { files: Vec<String> },
    Blocked { reason: &'static str },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsProblem {
    detail: String,
    needs_new_file: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Location {
    manual: bool,
    folder: Option<String>,
}

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum Steam {
    NotFound,
    Found {
        root: String,
        libraries: Vec<Library>,
        library_list_problem: Option<String>,
    },
}

#[derive(Serialize)]
struct Library {
    path: String,
    available: bool,
}

#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum State {
    NotFound,
    FolderMissing,
    NotTheGame {
        missing: Vec<String>,
    },
    UnknownToPlatform,
    Downloading {
        progress: Option<Progress>,
    },
    UpdatePending {
        installed: Option<String>,
        target: Option<String>,
        in_progress: bool,
    },
    Damaged {
        missing: Vec<String>,
    },
    AccessDenied {
        path: String,
    },
    Unreadable {
        path: String,
        detail: String,
    },
    UnverifiedVersion {
        build: Option<String>,
    },
    Ready {
        build: String,
    },
}

#[derive(Serialize)]
struct Progress {
    downloaded: Option<u64>,
    total: u64,
}

impl Overview {
    pub fn new(
        language: Language,
        game: Game,
        preferences: Preferences,
        settings_path: &Path,
        settings_problem: Option<SettingsProblem>,
        detection: Detection,
        play: Play,
    ) -> Self {
        let complete = matches!(
            detection.state,
            InstallState::Ready { .. }
                | InstallState::UnverifiedVersion { .. }
                | InstallState::UnknownToPlatform
        );
        let managed = detection
            .folder
            .as_deref()
            .and_then(|folder| gummi_deployment::managed(folder).ok())
            .unwrap_or_default();
        let own: Vec<_> = managed.into_iter().map(|file| file.path).collect();
        let unrecognised_files = detection
            .folder
            .as_deref()
            .filter(|_| complete)
            .and_then(|folder| adapter(game).unrecognised_files(folder, &own).ok())
            .map(|files| files.iter().map(|file| text(file)).collect());
        Self {
            play,
            session: session_name(adapter(game).steam().session()),
            installed_mods: own.len(),
            unrecognised_files,
            language: language.code(),
            game: game.id(),
            preferences,
            settings_path: text(settings_path),
            settings_problem,
            steam: detection.steam.into(),
            location: Location {
                manual: detection.source == LocationSource::Manual,
                folder: detection.folder.as_deref().map(text),
            },
            state: detection.state.into(),
        }
    }
}

impl Play {
    pub fn assess(game: Game, detection: &Detection) -> Self {
        // An interruption can leave the game incomplete, so it is looked for first.
        if let Some(folder) = &detection.folder
            && folder.is_dir()
        {
            match gummi_deployment::status(folder) {
                Ok(Status::Clean) => {}
                Ok(Status::Busy) if is_launch_pending() => {}
                Ok(Status::Busy) => return Self::Busy,
                Ok(Status::Interrupted) => return Self::Interrupted,
                Err(error) => {
                    return Self::Unreadable {
                        detail: error.to_string(),
                    };
                }
            }
        }
        match (adapter(game).steam().launcher(detection), &detection.state) {
            (Some(_), _) => Self::Available,
            (None, InstallState::Ready { .. } | InstallState::UnverifiedVersion { .. }) => {
                Self::OutsideSteam
            }
            (None, _) => Self::NotPlayable,
        }
    }
}

pub fn session_name(session: GameSession) -> &'static str {
    match session {
        GameSession::Idle => "idle",
        GameSession::Starting => "starting",
        GameSession::Running => "running",
        GameSession::Unknown => "unknown",
    }
}

pub fn blocker_name(blocker: Blocker) -> &'static str {
    match blocker {
        Blocker::GameActive => "gameActive",
        Blocker::SessionUnknown => "sessionUnknown",
        Blocker::FilesChanging => "filesChanging",
    }
}

impl From<&StorageError> for SettingsProblem {
    fn from(error: &StorageError) -> Self {
        Self {
            detail: error.to_string(),
            needs_new_file: error.needs_new_file(),
        }
    }
}

impl From<SteamStatus> for Steam {
    fn from(status: SteamStatus) -> Self {
        match status {
            SteamStatus::NotFound => Self::NotFound,
            SteamStatus::Found {
                root,
                libraries,
                library_list_problem,
            } => Self::Found {
                root: text(&root),
                libraries: libraries
                    .into_iter()
                    .map(|library| Library {
                        path: text(&library.path),
                        available: library.available,
                    })
                    .collect(),
                library_list_problem,
            },
        }
    }
}

impl From<InstallState> for State {
    fn from(state: InstallState) -> Self {
        let build = |id: Option<BuildId>| id.map(|id| id.to_string());
        let paths = |list: Vec<PathBuf>| list.iter().map(|path| text(path)).collect();
        match state {
            InstallState::NotFound => Self::NotFound,
            InstallState::FolderMissing => Self::FolderMissing,
            InstallState::NotTheGame { missing } => Self::NotTheGame {
                missing: paths(missing),
            },
            InstallState::UnknownToPlatform => Self::UnknownToPlatform,
            InstallState::Downloading(progress) => Self::Downloading {
                progress: progress
                    .map(|DownloadProgress { downloaded, total }| Progress { downloaded, total }),
            },
            InstallState::UpdatePending {
                installed,
                target,
                in_progress,
            } => Self::UpdatePending {
                installed: build(installed),
                target: build(target),
                in_progress,
            },
            InstallState::Damaged { missing } => Self::Damaged {
                missing: paths(missing),
            },
            InstallState::AccessDenied { path } => Self::AccessDenied { path: text(&path) },
            InstallState::Unreadable { path, detail } => Self::Unreadable {
                path: text(&path),
                detail,
            },
            InstallState::UnverifiedVersion { build: id } => {
                Self::UnverifiedVersion { build: build(id) }
            }
            InstallState::Ready { build } => Self::Ready {
                build: build.to_string(),
            },
        }
    }
}

fn text(path: &Path) -> String {
    path.display().to_string()
}
