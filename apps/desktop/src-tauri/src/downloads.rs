//! Commands about the queue of downloads, and how a complete one enters the library.

use std::sync::Arc;

use gummi_core::{ModId, Origin, ProfileId, RestoreReason, Settings};
use gummi_games::kh3;
use gummi_library::Library;
use gummi_providers::{Downloads, File, Item, Stage};
use gummi_storage::{Download, DownloadId, Purpose, Request};
use serde::Serialize;
use tauri::State;

use crate::SettingsFile;
use crate::explore::{Shared, parse_provider};
use crate::mods::{
    FailedFile, Failure, ImportReport, ImportedMod, OriginView, Outcome, change, hex,
    in_background, note_origin, open_library,
};

/// Inside the library, so that they are in the disk that the user chose for the mods.
const FOLDER: &str = "downloads";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadView {
    id: i64,
    name: String,
    file: String,
    origin: OriginView,
    size: Option<u64>,
    received: u64,
    /// There is a hash to check it with.
    verifiable: bool,
    purpose: &'static str,
    /// The profile that was in use when it was asked for.
    profile: i64,
    stage: &'static str,
    /// Why it failed.
    failure: Option<Failure>,
}

impl From<Item> for DownloadView {
    fn from(item: Item) -> Self {
        let request = item.download.request;
        let (stage, failure) = match item.stage {
            Stage::Waiting => ("waiting", None),
            Stage::Downloading => ("downloading", None),
            Stage::Checking => ("checking", None),
            Stage::Paused => ("paused", None),
            Stage::Ready => ("ready", None),
            Stage::Failed { reason, detail } => ("failed", Some(known_failure(&reason, detail))),
        };
        let release = request.origin.release();
        Self {
            id: item.download.id.0,
            file: release.map_or_else(String::new, |release| release.file.clone()),
            origin: OriginView::from(&request.origin),
            name: request.name,
            size: item.total,
            received: item.received,
            verifiable: request.sha256.is_some(),
            purpose: match request.purpose {
                Purpose::Import => "import",
                Purpose::Update(_) => "update",
                Purpose::Complete => "complete",
            },
            profile: request.profile,
            stage,
            failure,
        }
    }
}

/// The database can be from a later version, with reasons that this one does not know.
fn known_failure(reason: &str, detail: String) -> Failure {
    const REASONS: [&str; 14] = [
        "altered",
        "notAFile",
        "noSpace",
        "disk",
        "lost",
        "offline",
        "timedOut",
        "gone",
        "refused",
        "serverProblem",
        "limited",
        "forbiddenAddress",
        "unexpectedAnswer",
        "stopped",
    ];
    let known = REASONS.into_iter().find(|known| *known == reason);
    Failure::new(known.unwrap_or("other"), detail)
}

fn list(downloads: &Downloads) -> Outcome<Vec<DownloadView>> {
    let items = downloads.list()?.into_iter();
    Ok(items.map(DownloadView::from).collect())
}

/// Runs something on the queue and answers with how it is after it.
async fn on_queue(
    network: Shared<'_>,
    work: impl FnOnce(&Downloads) -> Outcome<()> + Send + 'static,
) -> Outcome<Vec<DownloadView>> {
    let network = Arc::clone(&network);
    in_background(move || {
        let downloads = network.downloads()?;
        work(&downloads)?;
        list(&downloads)
    })
    .await
}

#[tauri::command]
pub async fn load_downloads(network: Shared<'_>) -> Outcome<Vec<DownloadView>> {
    on_queue(network, |_| Ok(())).await
}

#[tauri::command]
pub async fn pause_download(network: Shared<'_>, id: i64) -> Outcome<Vec<DownloadView>> {
    on_queue(network, move |queue| Ok(queue.pause(DownloadId(id))?)).await
}

/// Also tries again one that failed.
#[tauri::command]
pub async fn resume_download(network: Shared<'_>, id: i64) -> Outcome<Vec<DownloadView>> {
    on_queue(network, move |queue| Ok(queue.resume(DownloadId(id))?)).await
}

#[tauri::command]
pub async fn remove_download(network: Shared<'_>, id: i64) -> Outcome<Vec<DownloadView>> {
    on_queue(network, move |queue| Ok(queue.remove(DownloadId(id))?)).await
}

/// Which file of which release, as the interface was shown it.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wanted {
    provider: String,
    project: String,
    tag: String,
    file: String,
    /// The mod that it is another version of.
    version_of: Option<i64>,
}

#[tauri::command]
pub async fn download_file(
    settings: State<'_, SettingsFile>,
    network: Shared<'_>,
    profile: i64,
    wanted: Wanted,
) -> Outcome<Vec<DownloadView>> {
    let (path, network) = (settings.0.clone(), Arc::clone(&network));
    in_background(move || {
        let gone = || Failure::new("outdated", "the source no longer has that file");
        let provider = parse_provider(&wanted.provider)?;
        let entry = network.entry(provider, &wanted.project)?;
        let mut releases = entry.releases.iter();
        let release = releases.find(|release| release.tag == wanted.tag);
        let release = release.ok_or_else(gone)?;
        let mut files = release.files.iter();
        let file = files
            .find(|file| file.name == wanted.file)
            .ok_or_else(gone)?;
        let origin = entry.origin(provider, release, file).ok_or_else(gone)?;
        let purpose = wanted.version_of.map_or(Purpose::Import, Purpose::Update);
        let library = open_library(&path)?;
        let downloads = network.downloads()?;
        downloads.add(&request(
            &library,
            &entry.name,
            file,
            origin,
            purpose,
            profile,
        ))?;
        list(&downloads)
    })
    .await
}

/// Downloads a mod that a profile lacks from where whoever shared it says. What arrives only
/// enters if it is exactly the one that is missing.
#[tauri::command]
pub async fn download_missing(
    settings: State<'_, SettingsFile>,
    network: Shared<'_>,
    profile: i64,
    id: String,
) -> Outcome<Vec<DownloadView>> {
    let (path, network) = (settings.0.clone(), Arc::clone(&network));
    in_background(move || {
        let library = open_library(&path)?;
        let lacking = library.lacking(ProfileId(profile))?;
        let mut lacking = lacking.into_iter();
        let missing = lacking.find(|missing| hex(&missing.content.sha256) == id);
        let missing = missing.ok_or_else(|| Failure::new("outdated", "it is not missing"))?;
        let origin = library.catalog.origins()?.remove(&missing.content.sha256);
        let origin = origin.ok_or_else(|| Failure::new("outdated", "nobody says where it is"))?;
        let origin = origin.origin;
        let file = network.services.find(&network.web, &origin)?;
        let downloads = network.downloads()?;
        let purpose = Purpose::Complete;
        downloads.add(&request(
            &library,
            &missing.name,
            &file,
            origin,
            purpose,
            profile,
        ))?;
        list(&downloads)
    })
    .await
}

fn request(
    library: &Library,
    name: &str,
    file: &File,
    origin: Origin,
    purpose: Purpose,
    profile: i64,
) -> Request {
    Request {
        name: name.to_owned(),
        address: file.address.clone(),
        size: Some(file.size),
        sha256: file.sha256,
        folder: library.root().join(FOLDER),
        purpose,
        profile,
        origin,
    }
}

/// Brings a complete download into the library, in the profile that the interface shows as
/// active. If it is refused, both the profile and the download stay as they were.
#[tauri::command]
pub async fn add_download(
    settings: State<'_, SettingsFile>,
    network: Shared<'_>,
    id: i64,
    profile: i64,
) -> Outcome<ImportReport> {
    let queue = Arc::clone(&network);
    let id = DownloadId(id);
    let ready = in_background(move || Ok(queue.downloads()?.ready(id)?)).await?;
    let Some((download, file)) = ready else {
        return Err(Failure::new("outdated", "the download is not complete"));
    };
    let name = file
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    let network = Arc::clone(&network);
    let work = move |library: &mut Library, _: &Settings| match add(
        library,
        &download,
        &file,
        &name,
        ProfileId(profile),
    ) {
        Ok(imported) => {
            network.downloads()?.remove(id)?;
            Ok((imported, Vec::new()))
        }
        Err(failure) => Ok((
            Vec::new(),
            vec![FailedFile {
                file: name,
                failure,
            }],
        )),
    };
    let ((imported, failures), library) = change(settings, work).await?;
    Ok(ImportReport {
        imported,
        failures,
        library,
    })
}

fn add(
    library: &mut Library,
    download: &Download,
    file: &std::path::Path,
    name: &str,
    active: ProfileId,
) -> Outcome<Vec<ImportedMod>> {
    let origin = &download.request.origin;
    if download.request.purpose == Purpose::Complete {
        library.locate(ProfileId(download.request.profile), file, kh3::NAMES)?;
        // Until now only whoever shared the profile said it.
        for (sha256, known) in library.catalog.origins()? {
            if known.origin == *origin {
                library.catalog.set_origin(sha256, origin, true)?;
            }
        }
        return Ok(vec![ImportedMod {
            name: download.request.name.clone(),
            file: name.to_owned(),
            result: "located",
            enabled: true,
            waits_for_consent: false,
        }]);
    }
    if library.catalog.active_profile()? != active {
        return Err(Failure::new("outdated", "another profile is active now"));
    }
    let siblings = from_same_project(library, origin)?;
    let owner = match download.request.purpose {
        // If it was removed or the library is another one now, it is new.
        Purpose::Update(id) => siblings.iter().copied().find(|known| *known == ModId(id)),
        _ => None,
    };
    if !siblings.is_empty() {
        // To be able to go back to exactly what there was.
        library
            .catalog
            .save_restore_point(active, RestoreReason::Replaced)?;
    }
    let Some(owner) = owner else {
        let found = library.import_over(file, kh3::NAMES, &siblings)?;
        note_origin(library, &found, origin)?;
        let found = found.into_iter();
        return Ok(found
            .map(|item| ImportedMod::new(name.to_owned(), item))
            .collect());
    };
    let version = library.update(owner, file, kh3::NAMES)?;
    let mods = library.catalog.mods()?;
    let mut imported = Vec::new();
    for item in mods.iter().filter(|item| item.id == owner) {
        let Some(version) = item.versions.iter().find(|known| known.id == version) else {
            continue;
        };
        library
            .catalog
            .set_origin(version.content.sha256, origin, true)?;
        let profile = library.profile(active)?;
        imported.push(ImportedMod {
            name: item.name.clone(),
            file: name.to_owned(),
            result: "update",
            enabled: profile.enabled().any(|entry| entry.mod_id == owner),
            waits_for_consent: !version.allowed,
        });
    }
    Ok(imported)
}

/// The mods in the library that some version of came from there.
fn from_same_project(library: &Library, origin: &Origin) -> Outcome<Vec<ModId>> {
    let origins = library.catalog.origins()?;
    let mods = library.catalog.mods()?.into_iter().filter(|item| {
        let mut known = item.versions.iter().filter_map(|version| {
            let known = origins.get(&version.content.sha256)?;
            Some(&known.origin)
        });
        known.any(|known| known.is_same_project(origin.provider(), origin.project()))
    });
    Ok(mods.map(|item| item.id).collect())
}
