use std::path::Path;

use gummi_core::{Detection, Game, Language, Settings};
use gummi_games::{adapter, steam};
use gummi_storage::{SettingsStore, StorageError, set_aside};
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::SettingsFile;
use crate::appearance::preferences;
use crate::play::is_launch_pending;
use crate::view::{Overview, Play, SettingsProblem};

pub type CommandResult<T> = Result<T, String>;

#[tauri::command]
pub async fn load_overview(file: State<'_, SettingsFile>) -> CommandResult<Overview> {
    let path = file.0.clone();
    in_background(move || Ok(overview(&path))).await
}

/// Returns `None` when the user closes the picker without choosing.
#[tauri::command]
pub async fn choose_game_folder(
    app: AppHandle,
    window: WebviewWindow,
    file: State<'_, SettingsFile>,
    title: String,
) -> CommandResult<Option<Overview>> {
    let path = file.0.clone();
    in_background(move || {
        let picked = app
            .dialog()
            .file()
            .set_title(title)
            .set_parent(&window)
            .blocking_pick_folder();
        let Some(picked) = picked else {
            return Ok(None);
        };
        let folder = picked.into_path().map_err(|error| error.to_string())?;
        save(&path, |store| {
            store.set_game_folder(store.load()?.game, Some(&folder))
        })?;
        Ok(Some(overview(&path)))
    })
    .await
}

#[tauri::command]
pub async fn use_automatic_detection(file: State<'_, SettingsFile>) -> CommandResult<Overview> {
    let path = file.0.clone();
    in_background(move || {
        save(&path, |store| {
            store.set_game_folder(store.load()?.game, None)
        })?;
        Ok(overview(&path))
    })
    .await
}

#[tauri::command]
pub async fn set_language(file: State<'_, SettingsFile>, language: String) -> CommandResult<()> {
    let language = Language::from_code(&language).ok_or("unknown language")?;
    let path = file.0.clone();
    in_background(move || save(&path, |store| store.set_language(language))).await
}

/// Each game has its own library, profiles and saves, so everything has to be read again.
#[tauri::command]
pub async fn select_game(file: State<'_, SettingsFile>, id: String) -> CommandResult<Overview> {
    let game = Game::from_id(&id).ok_or("unknown game")?;
    let path = file.0.clone();
    in_background(move || {
        if is_launch_pending() {
            return Err("Steam is still opening the other game".into());
        }
        save(&path, |store| store.set_game(game))?;
        Ok(overview(&path))
    })
    .await
}

/// Starts a new settings file, keeping the old one, but only if the current one is unusable.
#[tauri::command]
pub async fn replace_settings_file(file: State<'_, SettingsFile>) -> CommandResult<Overview> {
    let path = file.0.clone();
    in_background(move || {
        if load_settings(&path).is_err_and(|error| error.needs_new_file()) {
            set_aside(&path).map_err(|error| error.to_string())?;
        }
        Ok(overview(&path))
    })
    .await
}

pub fn overview(settings_file: &Path) -> Overview {
    let (settings, problem) = match load_settings(settings_file) {
        Ok(settings) => (settings, None),
        Err(error) => (Settings::default(), Some(SettingsProblem::from(&error))),
    };
    let detection = detect(&settings);
    let play = Play::assess(settings.game, &detection);
    let preferences = preferences(settings_file);
    Overview::new(
        settings.language,
        settings.game,
        preferences,
        settings_file,
        problem,
        detection,
        play,
    )
}

pub fn detect(settings: &Settings) -> Detection {
    adapter(settings.game).steam().detect(
        steam::locate_client().as_deref(),
        settings.game_folder.as_deref(),
    )
}

pub fn load_settings(path: &Path) -> Result<Settings, StorageError> {
    SettingsStore::open(path)?.load()
}

fn save(
    path: &Path,
    change: impl FnOnce(&SettingsStore) -> Result<(), StorageError>,
) -> CommandResult<()> {
    SettingsStore::open(path)
        .and_then(|store| change(&store))
        .map_err(|error| error.to_string())
}

/// Disk access can stall on slow or disconnected drives, so it never runs on the UI thread.
pub async fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> CommandResult<T> + Send + 'static,
) -> CommandResult<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| error.to_string())?
}
