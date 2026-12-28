//! Game adapters. They read Steam and the game and ask Steam to launch it, but never write.

mod collection;
mod installation;
mod kh02;
pub mod kh3;
pub mod steam;
mod vdf;

use std::path::{Path, PathBuf};
use std::{fs, io};

use gummi_core::{Game, ModId, PathError, RelativePath, Slot};

pub use installation::SteamGame;

/// What is different in each game: where its mods go and how it keeps its saved games.
pub trait Adapter: Sync {
    fn steam(&self) -> &SteamGame;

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

    /// The indexes of the packages with its original files, for the mods that change parts of
    /// them.
    fn originals(&self, _folder: &Path) -> Vec<PathBuf> {
        Vec::new()
    }

    /// The mod that a file belongs to, if its name says it.
    fn mod_at(&self, path: &RelativePath) -> Option<ModId>;

    /// The file that starts the code of the mods with the game.
    fn is_loader(&self, path: &RelativePath) -> bool;

    /// The list of mods that the loader starts, which GummiHub writes.
    fn is_start_list(&self, path: &RelativePath) -> bool;

    /// Settings that people edit by hand, so their changes are kept.
    fn is_settings(&self, path: &RelativePath) -> bool;

    /// The settings of the loader that make Steam open the game itself, and the line that says so.
    /// `None` if Steam already does.
    fn straight_to_game(&self) -> Option<(&'static str, &'static str)> {
        None
    }

    /// Where the saved games of each account of this computer are, by account.
    fn save_folders(&self, documents: &Path) -> io::Result<Vec<(String, PathBuf)>>;

    /// How the names of its saved games begin, if other games keep theirs in the same folder.
    fn save_prefix(&self) -> &'static str {
        ""
    }

    /// The game that a file is for, if it is another one that is in the same folder.
    fn other_owner(&self, _: &RelativePath) -> Option<Game> {
        None
    }
}

pub fn adapter(game: Game) -> &'static dyn Adapter {
    match game {
        Game::KingdomHearts3 => &kh3::KingdomHearts3,
        Game::KingdomHearts1 => &collection::KINGDOM_HEARTS_1,
        Game::ReChainOfMemories => &collection::RE_CHAIN_OF_MEMORIES,
        Game::KingdomHearts2 => &collection::KINGDOM_HEARTS_2,
        Game::BirthBySleep => &collection::BIRTH_BY_SLEEP,
        Game::DreamDropDistance => &collection::DREAM_DROP_DISTANCE,
        Game::FragmentaryPassage => &kh02::FragmentaryPassage,
    }
}

/// The folder of each Steam account, which is called like it.
fn accounts_in(root: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let entries = match fs::read_dir(root) {
        Err(error) if installation::is_absent(&error) => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        if let Some(account) = name.to_str()
            && account.bytes().all(|byte| byte.is_ascii_digit())
            && entry.file_type()?.is_dir()
        {
            found.push((account.to_owned(), entry.path()));
        }
    }
    found.sort();
    Ok(found)
}
