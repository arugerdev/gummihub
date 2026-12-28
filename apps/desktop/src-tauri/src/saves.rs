//! Commands about the copies of saved games.

use std::io;
use std::path::{Path, PathBuf};

use gummi_core::{Game, GameSession};
use gummi_games::adapter;
use gummi_saves::{Backup, Backups, Reason, SaveError, SaveFolder};
use serde::Serialize;
use tauri::State;

use crate::SettingsFile;
use crate::commands::load_settings;
use crate::mods::{Failure, Outcome, in_background};

#[derive(Clone)]
pub struct SavePlaces {
    /// `None` if Windows does not say where the documents are.
    pub documents: Option<PathBuf>,
    /// Where GummiHub keeps the copies of every game.
    pub data: PathBuf,
}

/// Those of one game.
struct GameSaves {
    game: Game,
    documents: Option<PathBuf>,
    backups: PathBuf,
}

impl SavePlaces {
    pub fn backups(&self, game: Game) -> PathBuf {
        self.data.join(game.folder("saves"))
    }

    fn of(&self, game: Game) -> GameSaves {
        GameSaves {
            game,
            documents: self.documents.clone(),
            backups: self.backups(game),
        }
    }

    /// Those of the game that is being used.
    fn current(&self, settings_file: &Path) -> GameSaves {
        self.of(load_settings(settings_file).unwrap_or_default().game)
    }
}

impl GameSaves {
    fn folders(&self) -> io::Result<Vec<SaveFolder>> {
        let Some(documents) = &self.documents else {
            return Ok(Vec::new());
        };
        let game = adapter(self.game);
        let found = game.save_folders(documents)?.into_iter();
        Ok(found
            .map(|(account, path)| SaveFolder {
                account,
                path,
                prefix: game.save_prefix(),
            })
            .collect())
    }

    fn copies(&self) -> Backups {
        Backups::new(self.backups.clone())
    }
}

impl From<SaveError> for Failure {
    fn from(error: SaveError) -> Self {
        let reason = match &error {
            SaveError::Nothing => "noSaves",
            SaveError::Changed => "savesChanged",
            SaveError::Damaged(_) => "copyDamaged",
            SaveError::NotFound => "copyGone",
            SaveError::HalfDone(_) => "halfRestored",
            SaveError::GameOpen => "gameOpen",
            SaveError::Link(_) | SaveError::Io { .. } => "savesUnreadable",
        };
        Self::new(reason, error)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavesView {
    folder: String,
    /// Steam accounts that have played on this computer.
    accounts: Vec<String>,
    /// Newest first.
    copies: Vec<CopyView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CopyView {
    id: String,
    account: String,
    reason: &'static str,
    created_at: u64,
    files: usize,
    size: u64,
    /// The account it belongs to is on this computer.
    restorable: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewView {
    effects: Vec<EffectView>,
    state: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EffectView {
    file: String,
    saved: Option<u64>,
    current: Option<u64>,
    same: bool,
}

#[tauri::command]
pub async fn load_saves(
    file: State<'_, SettingsFile>,
    places: State<'_, SavePlaces>,
) -> Outcome<SavesView> {
    let (path, places) = (file.0.clone(), places.inner().clone());
    in_background(move || view(&places.current(&path))).await
}

/// Answers whether there was something new to copy.
#[tauri::command]
pub async fn copy_saves(
    file: State<'_, SettingsFile>,
    places: State<'_, SavePlaces>,
) -> Outcome<(bool, SavesView)> {
    let (path, places) = (file.0.clone(), places.inner().clone());
    in_background(move || {
        let places = places.current(&path);
        let copied = copy_all(&places, Reason::Manual)?.ok_or(SaveError::Nothing)?;
        Ok((copied, view(&places)?))
    })
    .await
}

/// The game is about to be opened with mods, and one of them could damage a saved game.
pub fn copy_before_playing(places: &SavePlaces, game: Game) -> Outcome<()> {
    copy_all(&places.of(game), Reason::BeforePlaying).map(drop)
}

/// `None` when no account has saved games. One that fails does not leave the others without
/// their copy.
fn copy_all(places: &GameSaves, reason: Reason) -> Outcome<Option<bool>> {
    let mut copied = None;
    let mut failure = None;
    for folder in folders(places)? {
        match places.copies().create(&folder, reason) {
            Err(SaveError::Nothing) => {}
            Err(error) => failure = failure.or(Some(error)),
            Ok(copy) => copied = Some(copy.is_some() || copied == Some(true)),
        }
    }
    match failure {
        Some(error) => Err(error.into()),
        None => Ok(copied),
    }
}

#[tauri::command]
pub async fn preview_save_copy(
    file: State<'_, SettingsFile>,
    places: State<'_, SavePlaces>,
    id: String,
) -> Outcome<PreviewView> {
    let (path, places) = (file.0.clone(), places.inner().clone());
    in_background(move || {
        let places = places.current(&path);
        let backup = places.copies().find(&id)?;
        let preview = places
            .copies()
            .preview(&backup, &folder_of(&places, &backup)?)?;
        let effects = preview.effects.into_iter().map(|effect| EffectView {
            file: effect.path.file_name().to_owned(),
            saved: effect.saved,
            current: effect.current,
            same: effect.same,
        });
        Ok(PreviewView {
            effects: effects.collect(),
            state: preview.state,
        })
    })
    .await
}

/// `seen` identifies the saved games in the preview that the user accepted.
#[tauri::command]
pub async fn restore_save_copy(
    file: State<'_, SettingsFile>,
    places: State<'_, SavePlaces>,
    id: String,
    seen: String,
) -> Outcome<SavesView> {
    let (path, places) = (file.0.clone(), places.inner().clone());
    in_background(move || {
        let places = places.current(&path);
        let backup = places.copies().find(&id)?;
        let folder = folder_of(&places, &backup)?;
        let ready = || {
            adapter(places.game).steam().session() == GameSession::Idle
                && !crate::play::is_launch_pending()
        };
        places.copies().restore(&backup, &folder, &seen, &ready)?;
        view(&places)
    })
    .await
}

#[tauri::command]
pub async fn remove_save_copy(
    file: State<'_, SettingsFile>,
    places: State<'_, SavePlaces>,
    id: String,
) -> Outcome<SavesView> {
    let (path, places) = (file.0.clone(), places.inner().clone());
    in_background(move || {
        let places = places.current(&path);
        places.copies().remove(&id)?;
        view(&places)
    })
    .await
}

/// The game cannot open the saved games of another account and deletes them.
fn folder_of(places: &GameSaves, backup: &Backup) -> Outcome<SaveFolder> {
    let mut folders = folders(places)?.into_iter();
    folders
        .find(|folder| folder.account == backup.account)
        .ok_or_else(|| Failure::new("accountMissing", "that account has no folder here"))
}

fn folders(places: &GameSaves) -> Outcome<Vec<SaveFolder>> {
    let found = places.folders();
    found.map_err(|error| Failure::new("savesUnreadable", error))
}

fn view(places: &GameSaves) -> Outcome<SavesView> {
    let accounts: Vec<_> = folders(places)?.into_iter().map(|f| f.account).collect();
    let copies = places.copies().list()?;
    Ok(SavesView {
        folder: places.copies().root().display().to_string(),
        copies: copies
            .into_iter()
            .map(|copy| CopyView {
                restorable: accounts.contains(&copy.account),
                reason: match copy.reason {
                    Reason::Manual => "manual",
                    Reason::BeforePlaying => "beforePlaying",
                    Reason::BeforeRestoring => "beforeRestoring",
                },
                files: copy.files.len(),
                size: copy.files.iter().map(|file| file.content.size).sum(),
                id: copy.id,
                account: copy.account,
                created_at: copy.created_at,
            })
            .collect(),
        accounts,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::windows::fs::OpenOptionsExt;

    const GAME: Game = Game::KingdomHearts3;

    #[test]
    fn playing_with_mods_needs_a_copy_of_every_account_with_saves() {
        let dir = tempfile::tempdir().unwrap();
        let documents = dir.path().join("documents");
        let places = SavePlaces {
            documents: Some(documents.clone()),
            data: dir.path().to_owned(),
        };
        copy_before_playing(&places, GAME).unwrap();
        let steam = documents.join(r"My Games\KINGDOM HEARTS III\Steam");
        for account in ["1", "2", "3"] {
            fs::create_dir_all(steam.join(account).join(r"SaveGames\data")).unwrap();
        }
        let slot = |account| steam.join(account).join(r"SaveGames\data\slot0.bin");
        fs::write(slot("1"), "one").unwrap();
        fs::write(slot("2"), "two").unwrap();
        copy_before_playing(&places, GAME).unwrap();
        copy_before_playing(&places, GAME).unwrap();
        let mut accounts: Vec<_> = view(&places.of(GAME)).unwrap().copies;
        accounts.sort_by(|a, b| a.account.cmp(&b.account));
        let accounts: Vec<_> = accounts.iter().map(|c| c.account.as_str()).collect();
        assert_eq!(accounts, ["1", "2"]);

        fs::write(slot("2"), "newer").unwrap();
        fs::write(slot("1"), "x").unwrap();
        let mut exclusive = fs::OpenOptions::new();
        let _locked = exclusive.read(true).share_mode(0).open(slot("1")).unwrap();
        let failure = copy_before_playing(&places, GAME).unwrap_err();
        assert_eq!(failure.reason, "savesUnreadable");
        assert_eq!(view(&places.of(GAME)).unwrap().copies.len(), 3);
    }
}
