//! Commands to share a profile, compare it and return it to a previous state.

use std::fs;
use std::path::Path;

use gummi_core::{Comparison, InstallState, ModReference, ProfileId, RestorePointId, Settings};
use gummi_library::Library;
use gummi_packages::{EXTENSION, MAX_BYTES, Pack, PackError};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::SettingsFile;
use crate::commands::{detect, load_settings};
use crate::mods::{
    FailedFile, Failure, LibraryView, OriginView, Outcome, change, file_name, in_background,
    open_library, pick,
};

const FILTER_NAME: &str = "GummiPack";

/// What a pack would do, before doing it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackView {
    /// Goes back to `import_pack`, so what is imported is what was shown.
    text: String,
    name: String,
    mods: Vec<PackModView>,
    /// It was exported from another version of the game.
    other_build: bool,
    /// The profile that was exported to this pack or created from it.
    existing: Option<ExistingView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PackModView {
    name: String,
    file_name: String,
    size: u64,
    /// The exact file is in the library and is intact.
    available: bool,
    /// Where it is published, according to whoever shared it.
    origin: Option<OriginView>,
}

#[derive(Serialize)]
struct ExistingView {
    id: i64,
    name: String,
    comparison: ComparisonView,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonView {
    only_before: Vec<String>,
    only_after: Vec<String>,
    changed: Vec<ChangedView>,
    order: Option<OrderView>,
}

#[derive(Serialize)]
struct ChangedView {
    name: String,
    before: String,
    after: String,
}

#[derive(Serialize)]
struct OrderView {
    before: Vec<String>,
    after: Vec<String>,
}

impl From<Comparison> for ComparisonView {
    fn from(comparison: Comparison) -> Self {
        Self {
            only_before: comparison.only_before,
            only_after: comparison.only_after,
            changed: comparison
                .changed
                .into_iter()
                .map(|changed| ChangedView {
                    name: changed.name,
                    before: changed.file_before,
                    after: changed.file_after,
                })
                .collect(),
            order: comparison.order.map(|order| OrderView {
                before: order.before,
                after: order.after,
            }),
        }
    }
}

/// Where the mods of a pack go.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PackTarget {
    New { name: String },
    Existing { profile: i64 },
}

/// A list of mods to compare a profile with.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CompareWith {
    Profile { id: i64 },
    RestorePoint { id: i64 },
}

#[derive(Serialize)]
pub struct LocateReport {
    failures: Vec<FailedFile>,
    library: LibraryView,
}

impl From<PackError> for Failure {
    fn from(error: PackError) -> Self {
        let reason = match error {
            PackError::NotAPack(_) => "notAPack",
            PackError::NewerSchema(_) => "newerPack",
            PackError::OtherGame(_) => "packForAnotherGame",
            PackError::Invalid(_) => "invalidPack",
        };
        Self::new(reason, error)
    }
}

/// What is shared of a profile, with its name or with another.
pub fn write_pack(
    settings_file: &Path,
    profile: ProfileId,
    name: Option<&str>,
) -> Outcome<(String, String)> {
    let library = open_library(settings_file)?;
    let settings = load_settings(settings_file).map_err(|e| Failure::new("settings", e))?;
    pack_of(&library, &settings, profile, name)
}

pub fn pack_of(
    library: &Library,
    settings: &Settings,
    profile: ProfileId,
    name: Option<&str>,
) -> Outcome<(String, String)> {
    let profile = library.profile(profile)?;
    let name = name.map_or(profile.name, |name| name.trim().to_owned());
    let origins = library.catalog.origins()?.into_iter();
    let pack = Pack {
        mods: library.catalog.references(profile.id)?,
        origins: origins
            .map(|(sha256, known)| (sha256, known.origin))
            .collect(),
        id: profile.pack_id,
        name: name.clone(),
        game: library.game().code().to_owned(),
        steam_build: installed_build(settings),
    };
    let text = pack
        .to_json()
        .map_err(|error| Failure::new("other", error))?;
    // Whoever receives it must be able to read it.
    Pack::parse(&text, library.game().code())?;
    Ok((name, text))
}

/// Answers with the name of the file, or nothing if the user cancelled.
#[tauri::command]
pub async fn export_profile(
    app: AppHandle,
    window: WebviewWindow,
    file: State<'_, SettingsFile>,
    profile: i64,
    title: String,
) -> Outcome<Option<String>> {
    let settings_file = file.0.clone();
    in_background(move || {
        let (name, text) = write_pack(&settings_file, ProfileId(profile), None)?;
        let picked = app
            .dialog()
            .file()
            .set_title(title)
            .set_parent(&window)
            .add_filter(FILTER_NAME, &[EXTENSION])
            .set_file_name(format!("{}.{EXTENSION}", as_file_name(&name)))
            .blocking_save_file();
        let Some(target) = picked.and_then(|file| file.into_path().ok()) else {
            return Ok(None);
        };
        write_whole(&target, &text).map_err(|error| Failure::new("exportFailed", error))?;
        Ok(Some(file_name(&target)))
    })
    .await
}

/// What a pack would do. It checks the files that it needs, and no profile changes.
pub fn look_at_pack(settings_file: &Path, text: String) -> Outcome<PackView> {
    let mut library = open_library(settings_file)?;
    let pack = Pack::parse(&text, library.game().code())?;
    let settings = load_settings(settings_file).map_err(|e| Failure::new("settings", e))?;
    let lacking = library.verify(&pack.mods)?;
    let profiles = library.catalog.profiles()?;
    let existing = match profiles.iter().find(|other| other.pack_id == pack.id) {
        Some(profile) => {
            let current = library.catalog.references(profile.id)?;
            Some(ExistingView {
                id: profile.id.0,
                name: profile.name.clone(),
                comparison: library.compare(&current, &pack.mods)?.into(),
            })
        }
        None => None,
    };
    let installed = installed_build(&settings);
    Ok(PackView {
        name: pack.name,
        mods: pack
            .mods
            .iter()
            .map(|reference| PackModView {
                name: reference.name.clone(),
                file_name: reference.file_name.clone(),
                size: reference.content.size,
                origin: pack
                    .origins
                    .get(&reference.content.sha256)
                    .map(OriginView::from),
                available: !lacking
                    .iter()
                    .any(|lacking| lacking.content == reference.content),
            })
            .collect(),
        other_build: installed
            .zip(pack.steam_build)
            .is_some_and(|(installed, exported)| installed != exported),
        existing,
        text,
    })
}

/// Reads a pack and checks the files it needs. The profiles do not change.
#[tauri::command]
pub async fn open_pack(
    app: AppHandle,
    window: WebviewWindow,
    file: State<'_, SettingsFile>,
    title: String,
) -> Outcome<Option<PackView>> {
    let settings_file = file.0.clone();
    in_background(move || {
        let picked = app
            .dialog()
            .file()
            .set_title(title)
            .set_parent(&window)
            .add_filter(FILTER_NAME, &[EXTENSION, "json"])
            .blocking_pick_file();
        let Some(source) = picked.and_then(|file| file.into_path().ok()) else {
            return Ok(None);
        };
        look_at_pack(&settings_file, read_pack(&source)?).map(Some)
    })
    .await
}

#[tauri::command]
pub async fn import_pack(
    file: State<'_, SettingsFile>,
    text: String,
    target: PackTarget,
) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        let pack = Pack::parse(&text, library.game().code())?;
        match target {
            PackTarget::New { name } => {
                library
                    .catalog
                    .create_profile_with(&name, &pack.id, &pack.mods)?;
            }
            PackTarget::Existing { profile } => {
                library
                    .catalog
                    .replace_mods(ProfileId(profile), &pack.mods)?;
            }
        }
        for (sha256, origin) in &pack.origins {
            library.catalog.set_origin(*sha256, origin, false)?;
        }
        Ok(())
    };
    Ok(change(file, work).await?.1)
}

/// Brings in files that a profile lacks. Any other file is refused, even a newer version.
#[tauri::command]
pub async fn locate_mods(
    app: AppHandle,
    window: WebviewWindow,
    file: State<'_, SettingsFile>,
    profile: i64,
    title: String,
    folder: bool,
) -> Outcome<Option<LocateReport>> {
    let path = file.0.clone();
    let picked = in_background(move || Ok(pick(&app, &window, title, folder, &path))).await?;
    if picked.is_empty() {
        return Ok(None);
    }
    let work = move |library: &mut Library, _: &Settings| {
        let mut failures = Vec::new();
        for source in picked {
            if let Err(error) = library.locate(ProfileId(profile), &source) {
                failures.push(FailedFile {
                    file: file_name(&source),
                    failure: error.into(),
                });
            }
        }
        Ok(failures)
    };
    let (failures, library) = change(file, work).await?;
    Ok(Some(LocateReport { failures, library }))
}

#[tauri::command]
pub async fn forget_missing_mods(
    file: State<'_, SettingsFile>,
    profile: i64,
) -> Outcome<LibraryView> {
    let work =
        move |library: &mut Library, _: &Settings| Ok(library.forget_lacking(ProfileId(profile))?);
    Ok(change(file, work).await?.1)
}

/// Reads completely the files of a profile. The answer says which ones it lacks.
#[tauri::command]
pub async fn check_profile(file: State<'_, SettingsFile>, profile: i64) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        let wanted = library.catalog.references(ProfileId(profile))?;
        Ok(library.verify(&wanted)?)
    };
    Ok(change(file, work).await?.1)
}

/// What would change in `profile` to be like the other.
#[tauri::command]
pub async fn compare_profiles(
    file: State<'_, SettingsFile>,
    profile: i64,
    with: CompareWith,
) -> Outcome<ComparisonView> {
    let settings_file = file.0.clone();
    in_background(move || {
        let library = open_library(&settings_file)?;
        let before = library.catalog.references(ProfileId(profile))?;
        let after: Vec<ModReference> = match with {
            CompareWith::Profile { id } => library.catalog.references(ProfileId(id))?,
            CompareWith::RestorePoint { id } => library
                .catalog
                .restore_points(ProfileId(profile))?
                .into_iter()
                .find(|point| point.id.0 == id)
                .map(|point| point.mods)
                .ok_or_else(|| Failure::new("outdated", "the restore point is gone"))?,
        };
        Ok(library.compare(&before, &after)?.into())
    })
    .await
}

#[tauri::command]
pub async fn restore_profile(
    file: State<'_, SettingsFile>,
    profile: i64,
    point: i64,
) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        Ok(library
            .catalog
            .restore(ProfileId(profile), RestorePointId(point))?)
    };
    Ok(change(file, work).await?.1)
}

#[tauri::command]
pub async fn remove_restore_point(
    file: State<'_, SettingsFile>,
    point: i64,
) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        Ok(library
            .catalog
            .remove_restore_point(RestorePointId(point))?)
    };
    Ok(change(file, work).await?.1)
}

pub fn installed_build(settings: &Settings) -> Option<String> {
    match detect(settings).state {
        InstallState::Ready { build } => Some(build.to_string()),
        InstallState::UnverifiedVersion { build } => build.map(|build| build.to_string()),
        _ => None,
    }
}

fn read_pack(path: &Path) -> Outcome<String> {
    let unreadable = |error| Failure::new("packUnreadable", error);
    if fs::metadata(path).map_err(unreadable)?.len() > MAX_BYTES {
        return Err(Failure::new("notAPack", "it is too big"));
    }
    let bytes = fs::read(path).map_err(unreadable)?;
    String::from_utf8(bytes).map_err(|error| Failure::new("notAPack", error))
}

/// Never leaves half a file in place of the one that was there.
pub fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    let mut partial = path.as_os_str().to_owned();
    partial.push(".partial");
    fs::write(&partial, text)?;
    fs::rename(&partial, path).inspect_err(|_| {
        let _ = fs::remove_file(&partial);
    })
}

/// Only a suggestion: the dialog checks what the user finally writes.
pub fn as_file_name(name: &str) -> String {
    name.chars()
        .map(|c| if r#"<>:"/\|?*"#.contains(c) { '-' } else { c })
        .collect()
}
