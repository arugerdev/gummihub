use std::fmt;
use std::path::PathBuf;

/// Build number a platform assigns to a published version of a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildId(u64);

impl BuildId {
    /// Platforms use zero for "no build", so it is not a valid identifier.
    pub fn new(value: u64) -> Option<Self> {
        (value != 0).then_some(Self(value))
    }
}

impl fmt::Display for BuildId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadProgress {
    /// `None` when the platform has not recorded any progress yet.
    pub downloaded: Option<u64>,
    pub total: u64,
}

/// What the platform (for example Steam) claims about the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformRecord {
    Downloading(Option<DownloadProgress>),
    UpdatePending {
        installed: Option<BuildId>,
        target: Option<BuildId>,
        /// True while the platform is changing files, false while the update is only queued.
        in_progress: bool,
    },
    Damaged,
    Uninstalled,
    Installed(Option<BuildId>),
}

/// What is really on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileCheck {
    Complete,
    FolderMissing,
    Incomplete(Vec<PathBuf>),
    AccessDenied(PathBuf),
    Failed { path: PathBuf, detail: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallState {
    NotFound,
    /// The user chose a folder that no longer exists or is on a disconnected drive.
    FolderMissing,
    NotTheGame {
        missing: Vec<PathBuf>,
    },
    /// The files are there but the platform has no record of them.
    UnknownToPlatform,
    Downloading(Option<DownloadProgress>),
    UpdatePending {
        installed: Option<BuildId>,
        target: Option<BuildId>,
        /// True while the platform is changing files, false while the update is only queued.
        in_progress: bool,
    },
    Damaged {
        missing: Vec<PathBuf>,
    },
    AccessDenied {
        path: PathBuf,
    },
    Unreadable {
        path: PathBuf,
        detail: String,
    },
    /// Complete, but GummiHub has not been validated against this build.
    UnverifiedVersion {
        build: Option<BuildId>,
    },
    Ready {
        build: BuildId,
    },
}

impl InstallState {
    /// Contrasts the platform record with the files. Neither is trusted alone: the folder
    /// exists from the first second of a download, and a record can outlive its files.
    pub fn assess(
        record: Option<PlatformRecord>,
        verified_builds: &[BuildId],
        inspect_files: impl FnOnce() -> FileCheck,
    ) -> Self {
        let build = match record {
            Some(PlatformRecord::Downloading(progress)) => return Self::Downloading(progress),
            Some(PlatformRecord::UpdatePending {
                installed,
                target,
                in_progress,
            }) => {
                return match inspect_files() {
                    FileCheck::FolderMissing => Self::Damaged { missing: vec![] },
                    FileCheck::AccessDenied(path) => Self::AccessDenied { path },
                    FileCheck::Failed { path, detail } => Self::Unreadable { path, detail },
                    // Files can legitimately be absent while an update replaces them.
                    FileCheck::Complete | FileCheck::Incomplete(_) => Self::UpdatePending {
                        installed,
                        target,
                        in_progress,
                    },
                };
            }
            Some(PlatformRecord::Damaged) => return Self::Damaged { missing: vec![] },
            Some(PlatformRecord::Uninstalled) => return Self::NotFound,
            Some(PlatformRecord::Installed(build)) => Some(build),
            None => None,
        };

        match (inspect_files(), build) {
            (FileCheck::AccessDenied(path), _) => Self::AccessDenied { path },
            (FileCheck::Failed { path, detail }, _) => Self::Unreadable { path, detail },
            (FileCheck::FolderMissing, None) => Self::FolderMissing,
            (FileCheck::FolderMissing, Some(_)) => Self::Damaged { missing: vec![] },
            (FileCheck::Incomplete(missing), None) => Self::NotTheGame { missing },
            (FileCheck::Incomplete(missing), Some(_)) => Self::Damaged { missing },
            (FileCheck::Complete, None) => Self::UnknownToPlatform,
            (FileCheck::Complete, Some(build)) => match build {
                Some(build) if verified_builds.contains(&build) => Self::Ready { build },
                build => Self::UnverifiedVersion { build },
            },
        }
    }

    /// Orders candidates when several libraries mention the game. Higher is more usable.
    pub fn usability(&self) -> u8 {
        match self {
            Self::Ready { .. } => 6,
            Self::UnverifiedVersion { .. } => 5,
            Self::UpdatePending { .. } => 4,
            Self::Downloading(_) => 3,
            Self::Damaged { .. } | Self::AccessDenied { .. } | Self::Unreadable { .. } => 2,
            Self::UnknownToPlatform => 1,
            Self::NotFound | Self::FolderMissing | Self::NotTheGame { .. } => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocationSource {
    Automatic,
    Manual,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamLibrary {
    pub path: PathBuf,
    /// False when Steam lists the library but its drive or folder is not reachable.
    pub available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SteamStatus {
    NotFound,
    Found {
        root: PathBuf,
        libraries: Vec<SteamLibrary>,
        /// Set when Steam's library list exists but could not be understood.
        library_list_problem: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    pub steam: SteamStatus,
    pub source: LocationSource,
    pub folder: Option<PathBuf>,
    pub state: InstallState,
}
