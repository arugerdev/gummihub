//! Brings a package into the library of GummiHub, as its interface does.

use std::env;
use std::path::{Path, PathBuf};

use gummi_core::Game;
use gummi_library::{CATALOG, DEFAULT_FOLDER, Imported, Library, LibraryError};
use gummi_storage::{SettingsStore, StorageError};

/// Name of GummiHub's folder in the local data of the user. The same as in its configuration.
const APP_FOLDER: &str = "dev.gummihub.launcher";
const DATA_DIR_OVERRIDE: &str = "GUMMIHUB_DATA_DIR";

#[derive(Debug, thiserror::Error)]
pub enum ShelfError {
    /// GummiHub has not been opened yet, or its library is somewhere else.
    #[error("there is no library")]
    NoLibrary,
    #[error(transparent)]
    Settings(#[from] StorageError),
    #[error(transparent)]
    Library(#[from] LibraryError),
}

pub fn add(package: &Path) -> Result<Vec<Imported>, ShelfError> {
    let data = env::var_os(DATA_DIR_OVERRIDE).map(PathBuf::from);
    let local = || Some(PathBuf::from(env::var_os("LOCALAPPDATA")?).join(APP_FOLDER));
    let data = data.or_else(local).ok_or(ShelfError::NoLibrary)?;
    let settings = data.join("settings.db");
    if !settings.is_file() {
        return Err(ShelfError::NoLibrary);
    }
    // GummiForge only makes mods for this one.
    let game = Game::KingdomHearts3;
    let chosen = SettingsStore::open(&settings)?
        .load_for(game)?
        .library_folder;
    let folder = chosen.unwrap_or_else(|| data.join(game.folder(DEFAULT_FOLDER)));
    // An empty one in place of another that is missing would take every mod out of the game.
    if !folder.join(CATALOG).is_file() {
        return Err(ShelfError::NoLibrary);
    }
    Ok(Library::open(&folder, game)?.import(package)?)
}
