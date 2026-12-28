//! What is the same in every game of Steam: finding it, knowing whether it is whole and opening it.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use gummi_core::{
    BuildId, Detection, FileCheck, GameSession, InstallState, LocationSource, PlatformRecord,
    SteamStatus,
};

use crate::steam::{self, AppManifest, SteamFileError};

const ERROR_SHARING_VIOLATION: i32 = 32;

pub struct SteamGame {
    pub app_id: u32,
    /// Its folder in `steamapps\common`.
    pub folder: &'static str,
    pub executable: &'static str,
    /// Steam opens a menu to choose among several games, and this is the one of `executable`.
    pub in_menu: bool,
    /// Other games that run from the same folder.
    pub neighbours: &'static [&'static str],
    /// Without these, it is not this game or it is not whole.
    pub required_files: &'static [&'static str],
    /// Builds checked by hand inside the game. Empty until the first one is validated.
    pub verified_builds: &'static [BuildId],
}

impl SteamGame {
    /// Locates the game. A folder chosen by the user takes precedence over Steam.
    pub fn detect(&self, steam_root: Option<&Path>, chosen: Option<&Path>) -> Detection {
        let steam = steam::inspect_client(steam_root);
        let (source, folder, state) = match chosen {
            Some(folder) => (
                LocationSource::Manual,
                Some(folder.to_owned()),
                self.assess_chosen(folder),
            ),
            None => {
                let (folder, state) = self.search_libraries(&steam);
                (LocationSource::Automatic, folder, state)
            }
        };
        Detection {
            steam,
            source,
            folder,
            state,
        }
    }

    pub fn session(&self) -> GameSession {
        steam::session(self.app_id, self.executable, self.neighbours)
    }

    /// The client that would run exactly this installation. Steam launches its own registered
    /// copy, so a folder outside its libraries cannot be launched.
    pub fn launcher<'a>(&self, detection: &'a Detection) -> Option<&'a Path> {
        let playable = matches!(
            detection.state,
            InstallState::Ready { .. } | InstallState::UnverifiedVersion { .. }
        );
        let (
            SteamStatus::Found {
                root, libraries, ..
            },
            Some(folder),
            true,
        ) = (&detection.steam, &detection.folder, playable)
        else {
            return None;
        };
        let library = folder.ancestors().nth(3)?;
        libraries
            .iter()
            .any(|known| steam::same_location(&known.path, library))
            .then_some(root)
    }

    pub fn launch(&self, client_root: &Path) -> io::Result<()> {
        steam::launch(client_root, self.app_id)
    }

    /// Opens the game without the menu of its collection, once Steam is ready. `false` if it has
    /// no menu or Steam does not get ready, and then `launch` is what is left.
    pub fn launch_past_menu(&self, client_root: &Path, folder: &Path) -> bool {
        self.in_menu
            && steam::wake(client_root)
            && steam::start(&folder.join(self.executable), folder, self.app_id).is_ok()
    }

    /// What Steam shows for the game: `name` is one of its files.
    pub fn artwork(&self, client_root: &Path, name: &str) -> Option<PathBuf> {
        steam::artwork(client_root, self.app_id, name)
    }

    fn search_libraries(&self, steam: &SteamStatus) -> (Option<PathBuf>, InstallState) {
        let SteamStatus::Found { libraries, .. } = steam else {
            return (None, InstallState::NotFound);
        };
        libraries
            .iter()
            .filter(|library| library.available)
            .filter_map(|library| self.assess_library(&library.path.join("steamapps")))
            .max_by_key(|(_, state)| state.usability())
            .map_or((None, InstallState::NotFound), |(folder, state)| {
                (Some(folder), state)
            })
    }

    fn assess_library(&self, steamapps: &Path) -> Option<(PathBuf, InstallState)> {
        let default_folder = steamapps.join("common").join(self.folder);
        match AppManifest::read(steamapps, self.app_id) {
            Ok(Some(manifest)) => {
                let folder = manifest.folder(steamapps);
                let state = self.assess(&folder, Some(manifest.into_record()));
                (state != InstallState::NotFound).then_some((folder, state))
            }
            // Without a record only a complete copy is worth reporting; leftovers are not a game.
            Ok(None) => {
                let state = self.assess(&default_folder, None);
                (state == InstallState::UnknownToPlatform).then_some((default_folder, state))
            }
            Err(error) => Some((default_folder, self.manifest_failure(steamapps, &error))),
        }
    }

    fn assess_chosen(&self, folder: &Path) -> InstallState {
        match self.manifest_for(folder) {
            Ok(record) => self.assess(folder, record),
            Err(state) => state,
        }
    }

    /// A folder inside `steamapps\common` has its manifest two levels up, even when the
    /// library is not registered in the local Steam client.
    fn manifest_for(&self, folder: &Path) -> Result<Option<PlatformRecord>, InstallState> {
        let Some((name, steamapps)) = folder
            .file_name()
            .zip(folder.parent().and_then(Path::parent))
        else {
            return Ok(None);
        };
        match AppManifest::read(steamapps, self.app_id) {
            Ok(manifest) => Ok(manifest
                .filter(|manifest| name.to_str().is_some_and(|name| manifest.describes(name)))
                .map(AppManifest::into_record)),
            Err(error) => Err(self.manifest_failure(steamapps, &error)),
        }
    }

    fn manifest_failure(&self, steamapps: &Path, error: &SteamFileError) -> InstallState {
        let path = AppManifest::path(steamapps, self.app_id);
        match error {
            SteamFileError::Io(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                InstallState::AccessDenied { path }
            }
            error => InstallState::Unreadable {
                path,
                detail: error.to_string(),
            },
        }
    }

    fn assess(&self, folder: &Path, record: Option<PlatformRecord>) -> InstallState {
        InstallState::assess(record, self.verified_builds, || self.inspect_files(folder))
    }

    fn inspect_files(&self, folder: &Path) -> FileCheck {
        match fs::metadata(folder) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return FileCheck::FolderMissing,
            Err(error) => {
                return if is_absent(&error) {
                    FileCheck::FolderMissing
                } else {
                    failure(folder.to_owned(), &error)
                };
            }
        }
        let mut missing = Vec::new();
        for relative in self.required_files {
            let path = folder.join(relative);
            match has_content(&path) {
                Ok(true) => {}
                Ok(false) => missing.push(relative.into()),
                Err(error) if is_absent(&error) => missing.push(relative.into()),
                Err(error) => return failure(path, &error),
            }
        }
        if missing.is_empty() {
            FileCheck::Complete
        } else {
            FileCheck::Incomplete(missing)
        }
    }
}

/// Opens the file because Windows can report metadata for files the user cannot read.
fn has_content(path: &Path) -> io::Result<bool> {
    let metadata = match File::open(path) {
        Ok(file) => file.metadata()?,
        // Another program holds the file, so it exists and its metadata is enough.
        Err(error) if error.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => fs::metadata(path)?,
        Err(error) => return Err(error),
    };
    Ok(metadata.is_file() && metadata.len() > 0)
}

pub fn is_absent(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

fn failure(path: PathBuf, error: &io::Error) -> FileCheck {
    if error.kind() == io::ErrorKind::PermissionDenied {
        FileCheck::AccessDenied(path)
    } else {
        FileCheck::Failed {
            path,
            detail: error.to_string(),
        }
    }
}
