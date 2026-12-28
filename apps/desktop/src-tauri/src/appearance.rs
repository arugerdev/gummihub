//! How the interface looks and behaves, and the pictures that it shows.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use gummi_core::ProfileId;
use gummi_games::{adapter, steam};
use gummi_library::Library;
use gummi_storage::SettingsStore;
use serde::{Deserialize, Serialize};
use tauri::ipc::Response;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::SettingsFile;
use crate::commands::{detect, load_settings};
use crate::mods::{Failure, LibraryView, Outcome, change, in_background, open_library};
use crate::saves::SavePlaces;

const MAX_PICTURE: u64 = 40 * 1024 * 1024;
/// As text. The interface makes them smaller before saving them.
const MAX_COVER: usize = 600 * 1024;
const MAX_BACKDROP: usize = 6 * 1024 * 1024;

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    theme: Theme,
    contrast: bool,
    text_size: TextSize,
    less_motion: bool,
    start_view: StartView,
    minimize_on_play: bool,
    check_on_start: bool,
    backdrop: Backdrop,
    /// Shows GummiForge.
    create_mods: bool,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Theme {
    #[default]
    Dark,
    Light,
    System,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum TextSize {
    #[default]
    Normal,
    Large,
    Larger,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum StartView {
    #[default]
    Home,
    Profiles,
    Explore,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Backdrop {
    #[default]
    Steam,
    Scene,
    Picture,
}

/// The ones by default if there are none or they cannot be read: they are not worth a warning.
pub fn preferences(settings_file: &Path) -> Preferences {
    let saved = SettingsStore::open(settings_file).and_then(|store| store.interface());
    let saved = saved.ok().flatten();
    saved
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn store(settings_file: &Path) -> Outcome<SettingsStore> {
    SettingsStore::open(settings_file).map_err(|error| Failure::new("settings", error))
}

#[tauri::command]
pub async fn save_preferences(
    file: State<'_, SettingsFile>,
    preferences: Preferences,
) -> Outcome<()> {
    let path = file.0.clone();
    in_background(move || {
        let text =
            serde_json::to_string(&preferences).map_err(|error| Failure::new("other", error))?;
        store(&path)?
            .set_interface(&text)
            .map_err(|error| Failure::new("settings", error))
    })
    .await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Artwork {
    Hero,
    Logo,
    Icon,
}

/// What Steam shows for the game. It is read each time from its folder and never copied.
#[tauri::command]
pub async fn load_artwork(file: State<'_, SettingsFile>, kind: Artwork) -> Outcome<Response> {
    let settings = file.0.clone();
    in_background(move || {
        let name = match kind {
            Artwork::Hero => Some("library_hero.jpg"),
            Artwork::Logo => Some("logo.png"),
            Artwork::Icon => None,
        };
        let game = load_settings(&settings).unwrap_or_default().game;
        let of_game = |root: PathBuf| adapter(game).steam().artwork(&root, name);
        let path = steam::locate_client().and_then(of_game);
        let bytes = path.and_then(|path| read_picture(&path).ok());
        Ok(Response::new(bytes.unwrap_or_default()))
    })
    .await
}

fn read_picture(path: &Path) -> Outcome<Vec<u8>> {
    let unreadable = |error: std::io::Error| Failure::new("pictureUnreadable", error);
    let size = fs::metadata(path).map_err(unreadable)?.len();
    if size > MAX_PICTURE {
        return Err(Failure::new("pictureTooBig", size));
    }
    fs::read(path).map_err(unreadable)
}

/// Empty if the user closes the picker without choosing.
#[tauri::command]
pub async fn choose_picture(
    app: AppHandle,
    window: WebviewWindow,
    title: String,
) -> Outcome<Response> {
    in_background(move || {
        let picked = app
            .dialog()
            .file()
            .set_title(title)
            .set_parent(&window)
            .add_filter("PNG, JPG, WebP", &["png", "jpg", "jpeg", "webp"])
            .blocking_pick_file();
        let picked = picked.and_then(|file| file.into_path().ok());
        let bytes = picked.map(|path| read_picture(&path)).transpose()?;
        Ok(Response::new(bytes.unwrap_or_default()))
    })
    .await
}

/// Only pictures inside the text, so that showing one never connects.
fn is_picture(text: &str, limit: usize) -> bool {
    let content = ["png", "jpeg", "webp"]
        .iter()
        .find_map(|kind| text.strip_prefix(&format!("data:image/{kind};base64,")));
    text.len() <= limit
        && content.is_some_and(|content| {
            content
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"+/=".contains(&byte))
        })
}

fn is_scene(text: &str) -> bool {
    let name = text.strip_prefix("scene:");
    name.is_some_and(|name| {
        (1..=20).contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_lowercase())
    })
}

#[tauri::command]
pub async fn load_backdrop(file: State<'_, SettingsFile>) -> Outcome<Option<String>> {
    let path = file.0.clone();
    in_background(move || {
        let picture = store(&path)?.backdrop();
        let picture = picture.map_err(|error| Failure::new("settings", error))?;
        Ok(picture.filter(|picture| is_picture(picture, MAX_BACKDROP)))
    })
    .await
}

#[tauri::command]
pub async fn save_backdrop(file: State<'_, SettingsFile>, picture: String) -> Outcome<()> {
    if !is_picture(&picture, MAX_BACKDROP) {
        return Err(Failure::new("pictureUnreadable", "it is not a picture"));
    }
    let path = file.0.clone();
    in_background(move || {
        store(&path)?
            .set_backdrop(&picture)
            .map_err(|error| Failure::new("settings", error))
    })
    .await
}

/// `None` returns the profile to the one that GummiHub draws for it.
#[tauri::command]
pub async fn set_cover(
    file: State<'_, SettingsFile>,
    profile: i64,
    cover: Option<String>,
) -> Outcome<LibraryView> {
    let valid = |cover: &String| is_scene(cover) || is_picture(cover, MAX_COVER);
    if !cover.as_ref().is_none_or(valid) {
        return Err(Failure::new("pictureUnreadable", "it is not a picture"));
    }
    let work = move |library: &mut Library, _: &_| {
        let catalog = &mut library.catalog;
        Ok(catalog.set_cover(ProfileId(profile), cover.as_deref())?)
    };
    Ok(change(file, work).await?.1)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Place {
    Game,
    Library,
    Saves,
}

/// Opens one of the folders of the user in the file explorer.
#[tauri::command]
pub async fn open_folder(
    file: State<'_, SettingsFile>,
    places: State<'_, SavePlaces>,
    place: Place,
) -> Outcome<()> {
    let (path, places) = (file.0.clone(), places.inner().clone());
    in_background(move || {
        let folder = match place {
            Place::Game => {
                let settings = load_settings(&path).map_err(|e| Failure::new("settings", e))?;
                detect(&settings).folder
            }
            Place::Library => Some(open_library(&path)?.root().to_owned()),
            Place::Saves => {
                let game = load_settings(&path).unwrap_or_default().game;
                Some(places.backups(game))
            }
        };
        let folder = folder.filter(|folder| folder.is_dir());
        show_folder(&folder.ok_or_else(|| Failure::new("folderGone", "there is no folder"))?)
    })
    .await
}

/// Given something that is not a folder, the explorer could run it.
pub fn show_folder(folder: &Path) -> Outcome<()> {
    if !folder.is_dir() {
        return Err(Failure::new("folderGone", "the folder is gone"));
    }
    Command::new("explorer.exe")
        .arg(folder)
        .spawn()
        .map(drop)
        .map_err(|error| Failure::new("other", error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_never_leads_outside() {
        assert!(is_picture("data:image/webp;base64,UklGRg==", 100));
        assert!(is_scene("scene:night"));
        for other in [
            "https://example.com/a.png",
            "data:image/svg+xml;base64,PHN2Zz4=",
            "data:image/png;base64,AA\" onload=\"x",
            "scene:../a",
            "scene:",
        ] {
            assert!(!is_picture(other, 1000) && !is_scene(other), "{other}");
        }
        assert!(!is_picture("data:image/png;base64,AAAA", 10));
    }

    #[test]
    fn preferences_that_are_missing_or_unknown_do_not_break_the_rest() {
        let one: Preferences = serde_json::from_str(r#"{"theme":"light","later":1}"#).unwrap();
        assert_eq!(one.theme, Theme::Light);
        assert_eq!(one.start_view, StartView::Home);
    }
}
