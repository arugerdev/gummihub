//! Commands to send mods to the community. The interface never says which file: it is the one
//! that the person chose here.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use gummi_community::{LIMITS, MAX_MOD_BYTES, ModFile, Permission, Submission};
use gummi_contents::{InsideError, Inspection, Report, inspect};
use gummi_core::{Game, WebAddress};
use gummi_library::LibraryError;
use gummi_storage::fingerprint;
use serde::Serialize;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::SettingsFile;
use crate::community::Visit;
use crate::mods::{Failure, Outcome, file_name, hex, in_background};

/// The file that is about to be sent.
#[derive(Default)]
pub struct ChosenMod(Mutex<Option<(PathBuf, ModFile)>>);

impl ChosenMod {
    fn get(&self) -> Option<(PathBuf, ModFile)> {
        let chosen = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        chosen.clone()
    }

    fn set(&self, path: PathBuf, file: ModFile) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some((path, file));
    }
}

impl From<InsideError> for Failure {
    fn from(error: InsideError) -> Self {
        let detail = error.to_string();
        let (reason, subject) = match error {
            InsideError::Programs(paths) => ("hasPrograms", paths.into_iter().next()),
            InsideError::TooLarge => ("tooLargeToShare", None),
            error => return LibraryError::from(error).into(),
        };
        Self {
            reason,
            subject,
            detail,
        }
    }
}

#[derive(Serialize)]
pub struct ChosenView {
    file: ModFile,
    report: Report,
}

/// Looks inside in the same way as the server.
pub fn look_inside(path: &Path, scratch: &Path) -> Outcome<Inspection> {
    let failed = |error: std::io::Error| Failure::new("disk", error);
    // An interrupted one may have left something.
    let _ = fs::remove_dir_all(scratch);
    fs::create_dir_all(scratch).map_err(failed)?;
    let found = inspect(
        path,
        &file_name(path),
        Game::default().names(),
        LIMITS,
        scratch,
    );
    let _ = fs::remove_dir_all(scratch);
    Ok(found?)
}

/// `None` if the user closes the picker. Nothing is sent yet.
#[tauri::command]
pub async fn choose_mod_file(
    app: AppHandle,
    window: WebviewWindow,
    file: State<'_, SettingsFile>,
    chosen: State<'_, ChosenMod>,
    title: String,
) -> Outcome<Option<ChosenView>> {
    let scratch = file.0.with_file_name("inspection");
    let found = in_background(move || {
        let dialog = app.dialog().file().set_title(title).set_parent(&window);
        let picked = dialog.add_filter("PAK, ZIP", &["pak", "zip"]);
        let picked = picked.blocking_pick_file();
        let Some(path) = picked.and_then(|path| path.into_path().ok()) else {
            return Ok(None);
        };
        let failed = |error: std::io::Error| Failure::new("sourceUnreadable", error);
        if path.metadata().map_err(failed)?.len() > MAX_MOD_BYTES {
            return Err(InsideError::TooLarge.into());
        }
        let report = look_inside(&path, &scratch)?.report;
        let content = fingerprint(&path).map_err(failed)?;
        let file = ModFile {
            name: file_name(&path),
            size: content.size,
            sha256: hex(&content.sha256),
        };
        Ok(Some((path, file, report)))
    })
    .await?;
    let Some((path, file, report)) = found else {
        return Ok(None);
    };
    chosen.set(path, file.clone());
    Ok(Some(ChosenView { file, report }))
}

/// Sends the sheet and then its file. If something fails, sending it again replaces what
/// arrived. Answers with its code.
#[tauri::command]
pub async fn publish_mod(
    file: State<'_, SettingsFile>,
    chosen: State<'_, ChosenMod>,
    mut submission: Submission,
) -> Outcome<String> {
    let path = file.0.clone();
    let known = chosen.get();
    in_background(move || {
        let sheet = submission.sheet.as_mut();
        let sheet = sheet.ok_or_else(|| Failure::new("other", "there is no sheet"))?;
        let chosen = match sheet.permission {
            Permission::LinkOnly => None,
            _ => Some(known.ok_or_else(|| Failure::new("noFileChosen", "there is no file"))?),
        };
        sheet.file = chosen.as_ref().map(|(_, file)| file.clone());
        let visit = Visit::needed(&path)?;
        let token = visit.needed_token()?;
        let sent = visit.check(visit.server.publish(&submission, &token))?;
        if let (Some(upload), Some((path, _))) = (&sent.upload, &chosen) {
            visit.check(visit.server.upload(upload, path, &token))?;
        }
        Ok(sent.code)
    })
    .await
}

/// Opens in the browser an address that someone wrote. The interface shows it whole before.
#[tauri::command]
pub async fn open_sheet_page(address: String) -> Outcome<()> {
    in_background(move || {
        let page = WebAddress::parse(&address).filter(WebAddress::is_secure);
        let page = page.ok_or_else(|| Failure::new("forbiddenAddress", "it is not a web page"))?;
        tauri_plugin_opener::open_url(page.as_str(), None::<&str>)
            .map_err(|error| Failure::new("pageNotOpened", error))
    })
    .await
}
