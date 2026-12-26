//! Commands for whoever reviews mods. What is downloaded stays in a folder apart: neither the
//! library nor the game know about it until the reviewer decides to try it.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use gummi_community::{Call, ModFile, Refusal, Reply, Report, Waiting};
use gummi_core::RelativePath;
use gummi_providers::CommunityError;
use gummi_storage::fingerprint;
use serde::Serialize;
use tauri::State;

use crate::SettingsFile;
use crate::appearance::show_folder;
use crate::community::Visit;
use crate::mods::{Failure, ImportReport, Outcome, hex, import, in_background};
use crate::sharing::look_inside;

const FOLDER: &str = "review";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// What Windows answers when its antivirus does not let a file be opened.
const INFECTED: i32 = 225;
const REMOVED: i32 = 226;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Scan {
    NothingFound,
    Threat,
    /// It is turned off, or there is another antivirus.
    Unavailable,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewView {
    scan: Scan,
    /// What this computer sees inside is what the server said.
    same_report: bool,
}

fn place(settings_file: &Path, version: i64) -> PathBuf {
    settings_file
        .with_file_name(FOLDER)
        .join(version.to_string())
}

/// A name that someone else chose, only if it is one of a file.
pub fn safe_name(name: &str) -> String {
    let valid = RelativePath::parse(name).is_ok_and(|path| path.components().count() == 1);
    if valid {
        name.to_owned()
    } else if name.to_ascii_lowercase().ends_with(".pak") {
        "mod.pak".to_owned()
    } else {
        "mod.zip".to_owned()
    }
}

/// The file of `version` in the folder of the reviews.
fn downloaded(settings_file: &Path, version: i64) -> Outcome<PathBuf> {
    let failed = |error: io::Error| Failure::new("lost", error);
    let mut files = fs::read_dir(place(settings_file, version)).map_err(failed)?;
    let file = files
        .next()
        .ok_or_else(|| Failure::new("lost", "there is no file"))?;
    Ok(file.map_err(failed)?.path())
}

/// Downloads the file that waits for a decision, only if it is the one that was checked, and
/// has Windows look at it.
#[tauri::command]
pub async fn fetch_for_review(file: State<'_, SettingsFile>, version: i64) -> Outcome<ReviewView> {
    let path = file.0.clone();
    in_background(move || {
        let visit = Visit::needed(&path)?;
        let token = visit.needed_token()?;
        let reply = visit.check(visit.server.call(&Call::Queue, Some(&token)))?;
        let Reply::Queue(queue) = reply else {
            return Err(Failure::new("unexpectedAnswer", "it is not the queue"));
        };
        forget_decided(&path, &queue);
        let waiting = queue.into_iter().find(|item| item.version == version);
        let sheet = waiting.and_then(|item| item.sheet);
        let (wanted, report) = sheet
            .and_then(|sheet| sheet.file.zip(sheet.report))
            .ok_or(CommunityError::Refused(Refusal::NotFound))?;
        let folder = place(&path, version);
        let target = folder.join(safe_name(&wanted.name));
        if !holds(&target, &wanted) {
            let failed = |error: io::Error| Failure::new("disk", error);
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir_all(&folder).map_err(failed)?;
            match visit.server.file(version, &wanted, Some(&token), &target) {
                Err(CommunityError::Disk(error)) if is_infected(&error) => return Ok(THREAT),
                result => visit.check(result)?,
            }
        }
        look_at(&target, &path.with_file_name("inspection"), &report)
    })
    .await
}

const THREAT: ReviewView = ReviewView {
    scan: Scan::Threat,
    same_report: false,
};

fn look_at(target: &Path, scratch: &Path, report: &Report) -> Outcome<ReviewView> {
    let scan = scan(target);
    // If it does not let it be read, there is nothing else to look at.
    match fs::File::open(target) {
        Err(error) if is_infected(&error) || error.kind() == io::ErrorKind::NotFound => {
            return Ok(THREAT);
        }
        _ => {}
    }
    let seen = look_inside(target, scratch).map(|found| found.report);
    Ok(ReviewView {
        scan,
        same_report: seen.is_ok_and(|seen| seen == *report),
    })
}

fn holds(path: &Path, wanted: &ModFile) -> bool {
    fingerprint(path)
        .is_ok_and(|found| found.size == wanted.size && hex(&found.sha256) == wanted.sha256)
}

fn is_infected(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(INFECTED | REMOVED))
}

/// What someone else decided, or what was withdrawn, is no longer needed here.
fn forget_decided(settings_file: &Path, queue: &[Waiting]) {
    let Ok(folders) = fs::read_dir(settings_file.with_file_name(FOLDER)) else {
        return;
    };
    for folder in folders.flatten() {
        let name = folder.file_name();
        let waits = |item: &Waiting| name == OsString::from(item.version.to_string());
        if !queue.iter().any(waits) {
            let _ = fs::remove_dir_all(folder.path());
        }
    }
}

fn scan(path: &Path) -> Scan {
    let Some(program) = defender() else {
        return Scan::Unavailable;
    };
    let output = Command::new(program)
        .args(["-Scan", "-ScanType", "3", "-DisableRemediation", "-File"])
        .arg(path)
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match output {
        Ok(output) => read_scan(
            output.status.code(),
            &String::from_utf8_lossy(&output.stdout),
        ),
        Err(_) => Scan::Unavailable,
    }
}

/// It also ends with 2 when it cannot scan, and then it gives the number of the error.
fn read_scan(code: Option<i32>, text: &str) -> Scan {
    match code {
        Some(0) => Scan::NothingFound,
        Some(2) if !text.contains("hr = 0x") => Scan::Threat,
        _ => Scan::Unavailable,
    }
}

/// The antivirus of Windows. Its updates bring newer ones, each one in its folder.
fn defender() -> Option<PathBuf> {
    const PROGRAM: &str = "MpCmdRun.exe";
    let data = PathBuf::from(std::env::var_os("ProgramData")?);
    let versions = fs::read_dir(data.join("Microsoft/Windows Defender/Platform"));
    let mut versions: Vec<_> = versions
        .into_iter()
        .flatten()
        .flatten()
        .map(|folder| folder.path().join(PROGRAM))
        .filter(|program| program.is_file())
        .collect();
    versions.sort();
    versions.pop().or_else(|| {
        let own = PathBuf::from(std::env::var_os("ProgramFiles")?);
        let own = own.join("Windows Defender").join(PROGRAM);
        own.is_file().then_some(own)
    })
}

#[tauri::command]
pub async fn show_review(file: State<'_, SettingsFile>, version: i64) -> Outcome<()> {
    let folder = place(&file.0, version);
    in_background(move || show_folder(&folder)).await
}

/// Brings it into the library of the reviewer, to try it in the game.
#[tauri::command]
pub async fn import_review(file: State<'_, SettingsFile>, version: i64) -> Outcome<ImportReport> {
    let path = downloaded(&file.0, version)?;
    import(file, vec![path], None).await
}

#[tauri::command]
pub async fn discard_review(file: State<'_, SettingsFile>, version: i64) -> Outcome<()> {
    let folder = place(&file.0, version);
    in_background(move || match fs::remove_dir_all(&folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(Failure::new("disk", error)),
        _ => Ok(()),
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scan_that_was_not_done_is_not_taken_for_a_clean_one() {
        let clean = "Scan starting...\nScanning C:\\a.zip found no threats.";
        assert_eq!(read_scan(Some(0), clean), Scan::NothingFound);
        let found = "LIST OF DETECTED THREATS\nThreat : Virus:DOS/Something";
        assert_eq!(read_scan(Some(2), found), Scan::Threat);
        let off = "CmdTool: Failed with hr = 0x800106ba. Check C:\\x.log for more information";
        assert_eq!(read_scan(Some(2), off), Scan::Unavailable);
        assert_eq!(read_scan(None, ""), Scan::Unavailable);
    }

    #[test]
    fn the_name_of_a_file_cannot_take_it_elsewhere() {
        assert_eq!(safe_name("Reloj de Sora.zip"), "Reloj de Sora.zip");
        for other in ["../a.pak", "C:\\a.pak", "con.pak", "a/b.pak", "a:b.pak"] {
            assert_eq!(safe_name(other), "mod.pak", "{other}");
        }
        assert_eq!(safe_name(""), "mod.zip");
    }
}
