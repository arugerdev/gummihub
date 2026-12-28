//! Game adapters. They read Steam and the game and ask Steam to launch it, but never write.

mod installation;
pub mod kh3;
pub mod steam;
mod vdf;

use std::io;
use std::path::{Path, PathBuf};

use gummi_core::{Game, ModId, PathError, RelativePath, Slot};

pub use installation::SteamGame;

/// What is different in each game: where its mods go and how it keeps its saved games.
pub trait Adapter: Sync {
    fn steam(&self) -> &'static SteamGame;

    /// What the game does not ship in the places that mods use, except what is in `managed`.
    fn unrecognised_files(
        &self,
        folder: &Path,
        managed: &[RelativePath],
    ) -> io::Result<Vec<PathBuf>>;

    /// Code that is not in `managed` and does nothing until the loader of the game starts.
    fn unlisted_code(&self, folder: &Path, managed: &[RelativePath]) -> io::Result<Vec<PathBuf>>;

    /// Which of the unrecognised files are mods that GummiHub could manage.
    fn external_mods(&self, folder: &Path, unrecognised: &[PathBuf]) -> Vec<RelativePath>;

    /// Every place where GummiHub can write.
    fn allowed_places(&self) -> Result<Vec<RelativePath>, PathError>;

    /// Where a file of a mod goes.
    fn destination(&self, slot: &Slot<'_>) -> Result<RelativePath, PathError>;

    /// The mod that a file belongs to, if its name says it.
    fn mod_at(&self, path: &RelativePath) -> Option<ModId>;

    /// The file that starts the code of the mods with the game.
    fn is_loader(&self, path: &RelativePath) -> bool;

    /// The list of mods that the loader starts, which GummiHub writes.
    fn is_start_list(&self, path: &RelativePath) -> bool;

    /// Settings that people edit by hand, so their changes are kept.
    fn is_settings(&self, path: &RelativePath) -> bool;

    /// Where the saved games of each account of this computer are, by account.
    fn save_folders(&self, documents: &Path) -> io::Result<Vec<(String, PathBuf)>>;
}

pub fn adapter(game: Game) -> &'static dyn Adapter {
    match game {
        Game::KingdomHearts3 => &kh3::KingdomHearts3,
    }
}
