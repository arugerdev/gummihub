//! Commands about the library and the profiles. All of them answer with the new state.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use gummi_core::{
    Content, DesiredFile, Family, Game, ManagedFile, Mod, ModId, ModVersion, Origin, Overlap,
    Problem, Profile, ProfileId, Provider, RelativePath, Resolution, RestoreReason, Role, Settings,
    StoredFile, VersionId,
};
use gummi_deployment::{DeployError, Deployment};
use gummi_games::{Adapter, adapter};
use gummi_library::{
    ArrivalKind, CATALOG, CatalogError, DEFAULT_FOLDER, Imported, Library, LibraryError,
    ManifestError, Originals, PackageError, PakError, Relocation, SourceError,
};
use gummi_storage::{KnownOrigin, SettingsStore, fingerprint};
use serde::Serialize;
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::SettingsFile;
use crate::commands::{detect, load_settings};
use crate::friends;
use crate::loader;
use crate::play::{LAUNCH_PENDING, is_launch_pending};
use crate::straight;

/// Created inside a folder that already has other things.
const FOLDER_NAME: &str = "GummiHub";
const MAX_LISTED_FILES: usize = 20;
const MAX_READ_AT_ONCE: u64 = 1024 * 1024;

/// Something the interface can explain. `detail` is technical and only shown on demand.
#[derive(Debug, Serialize)]
pub struct Failure {
    pub reason: &'static str,
    pub subject: Option<String>,
    pub detail: String,
}

impl Failure {
    pub fn new(reason: &'static str, detail: impl ToString) -> Self {
        Self {
            reason,
            subject: None,
            detail: detail.to_string(),
        }
    }
}

impl From<LibraryError> for Failure {
    fn from(error: LibraryError) -> Self {
        let detail = error.to_string();
        let (reason, subject) = match error {
            LibraryError::Pak(PakError::NotAPak | PakError::Empty) => ("notAPak", None),
            LibraryError::Pak(PakError::NewerVersion(_)) => ("newerPak", None),
            LibraryError::Pak(PakError::Encrypted) => ("encryptedPak", None),
            LibraryError::Pak(PakError::Damaged) => ("damagedPak", None),
            LibraryError::Blueprint => ("blueprint", None),
            LibraryError::Source(SourceError::OtherArchive) => ("otherArchive", None),
            LibraryError::Source(SourceError::Encrypted) => ("encryptedArchive", None),
            LibraryError::Source(SourceError::BadArchive(_) | SourceError::Compression) => {
                ("damagedArchive", None)
            }
            LibraryError::Source(SourceError::Io(_)) => ("sourceUnreadable", None),
            LibraryError::Source(_) => ("unsafeArchive", None),
            LibraryError::Package(PackageError::TooMany) => ("unsafeArchive", None),
            LibraryError::Package(PackageError::Nothing) => ("nothingInside", None),
            LibraryError::Package(PackageError::OldLoader) => ("oldLoader", None),
            LibraryError::Package(PackageError::Ambiguous) => ("ambiguous", None),
            LibraryError::Package(PackageError::NoGameFiles) => ("noGameFiles", None),
            LibraryError::Package(PackageError::NeedsMixing) => ("needsMixing", None),
            LibraryError::Package(PackageError::MissingPart) => ("missingPart", None),
            LibraryError::Package(PackageError::AnotherGame) => ("anotherGame", None),
            LibraryError::Package(PackageError::Library) => ("hasLibrary", None),
            LibraryError::Package(PackageError::Code) => ("hasCode", None),
            LibraryError::Package(PackageError::BadSheet) => ("badSheet", None),
            LibraryError::Manifest(ManifestError::NewerSchema(_)) => ("newerManifest", None),
            LibraryError::Manifest(_) => ("badManifest", None),
            LibraryError::SeveralInside => ("severalInside", None),
            LibraryError::BelongsToAnother(name) => ("belongsToAnother", Some(name)),
            LibraryError::AnotherMod(name) => ("anotherMod", Some(name)),
            LibraryError::NoSpace { .. } => ("noSpace", None),
            LibraryError::Busy => ("libraryBusy", None),
            LibraryError::Overlapping => ("overlappingFolder", None),
            LibraryError::NotEmpty => ("folderNotEmpty", None),
            LibraryError::CatalogMissing => ("catalogMissing", None),
            LibraryError::Damaged(name) => ("modDamaged", Some(name)),
            LibraryError::NotMissing => ("notMissing", None),
            LibraryError::Incomplete(names) => ("incomplete", names.into_iter().next()),
            LibraryError::OtherVersionOn(name) => ("otherVersionOn", Some(name)),
            LibraryError::Catalog(CatalogError::SameMod(name)) => ("sameMod", Some(name)),
            LibraryError::Catalog(CatalogError::InvalidName) => ("invalidName", None),
            LibraryError::Catalog(CatalogError::NameTaken) => ("nameTaken", None),
            LibraryError::Catalog(CatalogError::VersionInUse) => ("versionInUse", None),
            LibraryError::Catalog(CatalogError::NotFound) => ("outdated", None),
            _ => ("other", None),
        };
        Self {
            reason,
            subject,
            detail,
        }
    }
}

impl From<CatalogError> for Failure {
    fn from(error: CatalogError) -> Self {
        LibraryError::from(error).into()
    }
}

pub type Outcome<T> = Result<T, Failure>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryView {
    folder: String,
    profiles: Vec<ProfileView>,
    active_profile: i64,
    mods: Vec<ModView>,
    installed: Installed,
    /// Settings in the game that someone edited, so the ones of the mods are not used.
    kept_settings: Vec<String>,
    /// PAKs put in the game by other means that could be brought in.
    external: Vec<String>,
    /// Why the active profile cannot be installed as it is.
    problems: Vec<ProblemView>,
    /// A mod needs a program to work in the game, and it is not in the library.
    lacks_loader: bool,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ProblemView {
    NeedsLoader {
        name: String,
    },
    Requires {
        name: String,
        /// Its name, if some version of it is in the library, or what the author calls it.
        other: String,
        range: String,
        found: Option<String>,
    },
    Incompatible {
        name: String,
        other: String,
    },
    Cycle {
        names: Vec<String>,
    },
    SamePlace {
        name: String,
        other: String,
    },
}

impl ProblemView {
    pub fn new(problem: Problem, mods: &[Mod]) -> Self {
        match problem {
            Problem::NeedsLoader { name } => Self::NeedsLoader { name },
            Problem::Requires {
                name,
                id,
                range,
                found,
            } => {
                let known = mods.iter().find(|other| {
                    let mut manifests = other.versions.iter().filter_map(|v| v.manifest.as_ref());
                    manifests.any(|manifest| manifest.id == id)
                });
                Self::Requires {
                    name,
                    other: known.map_or(id, |known| known.name.clone()),
                    range,
                    found,
                }
            }
            Problem::Incompatible { name, other } => Self::Incompatible { name, other },
            Problem::Cycle { names } => Self::Cycle { names },
            Problem::SamePlace { name, other } => Self::SamePlace { name, other },
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProfileView {
    id: i64,
    /// How its GummiPacks are known.
    pack_id: String,
    name: String,
    mods: Vec<String>,
    /// Mods it should have on but that cannot be installed.
    missing: Vec<MissingView>,
    /// Newest first.
    restore_points: Vec<RestorePointView>,
    cover: Option<String>,
    played_at: Option<i64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MissingView {
    /// The SHA-256 of its content.
    id: String,
    origin: Option<OriginView>,
    name: String,
    file_name: String,
    size: u64,
}

/// Where a mod is published.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OriginView {
    provider: &'static str,
    project: String,
    release: Option<String>,
    page: String,
    /// GummiHub can download that exact file.
    downloadable: bool,
    /// Only whoever shared the profile says so.
    claimed: bool,
}

impl From<&KnownOrigin> for OriginView {
    fn from(known: &KnownOrigin) -> Self {
        Self {
            claimed: !known.seen,
            ..Self::from(&known.origin)
        }
    }
}

impl From<&Origin> for OriginView {
    fn from(origin: &Origin) -> Self {
        Self {
            provider: origin.provider().name(),
            project: origin.project().to_owned(),
            release: origin.release().map(|release| release.tag.clone()),
            page: origin.page().to_string(),
            downloadable: origin.release().is_some(),
            claimed: false,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RestorePointView {
    id: i64,
    saved_at: i64,
    /// Otherwise something was about to replace it.
    applied: bool,
    mods: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModView {
    id: i64,
    name: String,
    /// Newest first.
    versions: Vec<VersionView>,
    /// Version the active profile uses, or would use.
    version: i64,
    enabled: bool,
    /// Place among the enabled mods, from 1. Lower wins.
    priority: Option<usize>,
    overlaps: Vec<OverlapView>,
    /// Profiles where it is on.
    profiles: Vec<String>,
    /// Profiles with restore points that use it.
    saved_in: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VersionView {
    id: i64,
    origin: Option<OriginView>,
    file_name: String,
    imported_at: i64,
    size: u64,
    file_count: u32,
    for_this_game: bool,
    kind: &'static str,
    /// The number its author gives it.
    number: Option<String>,
    /// Scripts and libraries that would run.
    code: Vec<String>,
    code_count: usize,
    /// It is given the friends of the user when they play.
    receives_friends: bool,
    has_libraries: bool,
    allowed: bool,
    /// It came with a UE4SS that is not the one in use.
    other_loader: bool,
    available: bool,
    /// No profile or restore point refers to it and the mod has others.
    removable: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OverlapView {
    other: String,
    wins: bool,
    /// The one with priority only changes parts of the files.
    combined: bool,
    count: usize,
    files: Vec<String>,
}

/// How the game folder compares with the active profile, according to GummiHub's record.
#[derive(Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Installed {
    /// There is no installation, or its record cannot be read. Home explains why.
    Unknown,
    Same,
    Different {
        added: Vec<String>,
        removed: Vec<String>,
        /// Other games with mods in the same folder. All of them leave.
        other_games: Vec<&'static str>,
        /// Nothing enters or leaves, but the order changes or a file was altered.
        rearranged: bool,
        bytes: u64,
    },
}

#[derive(Serialize)]
pub struct ImportReport {
    pub imported: Vec<ImportedMod>,
    pub failures: Vec<FailedFile>,
    pub library: LibraryView,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedMod {
    pub name: String,
    /// What was chosen, which can have several mods.
    pub file: String,
    pub result: &'static str,
    pub enabled: bool,
    pub waits_for_consent: bool,
}

impl ImportedMod {
    pub fn new(file: String, imported: Imported) -> Self {
        Self {
            name: imported.name,
            file,
            result: match imported.arrival {
                ArrivalKind::New => "new",
                ArrivalKind::Known => "known",
                ArrivalKind::Update => "update",
                ArrivalKind::SpareLoader => "spareLoader",
            },
            enabled: imported.enabled,
            waits_for_consent: imported.waits_for_consent,
        }
    }
}

#[derive(Serialize)]
pub struct FailedFile {
    pub file: String,
    pub failure: Failure,
}

#[derive(Serialize)]
pub struct MoveReport {
    result: &'static str,
    library: LibraryView,
}

/// Opens the library, but never starts an empty one in place of another that is missing:
/// applying it would take every mod out of the game.
pub fn open_library(settings_file: &Path) -> Outcome<Library> {
    let settings = load_settings(settings_file).map_err(|e| Failure::new("settings", e))?;
    let folder = match settings.library_folder {
        Some(folder) => {
            if !folder.join(CATALOG).is_file() {
                return Err(Failure {
                    reason: "libraryMissing",
                    subject: Some(folder.display().to_string()),
                    detail: "the library is not in its folder".into(),
                });
            }
            folder
        }
        None => {
            let folder = default_folder(settings_file, settings.game);
            if !folder.join(CATALOG).is_file() && has_mods_installed(&settings) {
                // The settings that knew where the library is were lost.
                return Err(Failure::new(
                    "libraryForgotten",
                    "there are mods in the game, but no library in the default folder",
                ));
            }
            folder
        }
    };
    Library::open(&folder, settings.game).map_err(|error| Failure {
        reason: match error {
            LibraryError::CatalogMissing => "catalogMissing",
            _ => "libraryUnreadable",
        },
        subject: Some(folder.display().to_string()),
        detail: error.to_string(),
    })
}

fn has_mods_installed(settings: &Settings) -> bool {
    detect(settings)
        .folder
        .and_then(|folder| gummi_deployment::managed(&folder).ok())
        .is_some_and(|record| {
            // What another game of the same folder has there says nothing about this one.
            let game = adapter(settings.game);
            !record.is_empty()
                && !record
                    .iter()
                    .any(|file| game.other_owner(&file.path).is_some())
        })
}

fn default_folder(settings_file: &Path, game: Game) -> PathBuf {
    settings_file.with_file_name(game.folder(DEFAULT_FOLDER))
}

/// True when the record matches and the files are still there. Only the small ones are read,
/// such as scripts: with a large PAK it would delay every launch, so its size is enough. Changing
/// the installation does read them all.
pub fn is_installed(
    game: &dyn Adapter,
    folder: &Path,
    record: &[ManagedFile],
    desired: &[DesiredFile],
) -> bool {
    let wanted: BTreeMap<_, _> = desired.iter().map(|f| (&f.path, f.content)).collect();
    record.len() == wanted.len()
        && record.iter().all(|file| {
            wanted.get(&file.path) == Some(&file.content) && {
                let path = file.path.under(folder);
                let size = file.content.size;
                let is_same = path
                    .symlink_metadata()
                    .is_ok_and(|metadata| metadata.is_file() && metadata.len() == size)
                    && (size > MAX_READ_AT_ONCE
                        || fingerprint(&path).is_ok_and(|content| content == file.content));
                is_same || straight::is_only_asked(game, folder, file)
            }
        })
}

/// What is left to compare once the changes in settings that people edit are respected.
pub struct Settled {
    pub desired: Vec<DesiredFile>,
    pub record: Vec<ManagedFile>,
    pub resolutions: BTreeMap<RelativePath, Resolution>,
    /// Settings that the profile has and that stay as someone left them.
    pub kept: Vec<RelativePath>,
}

/// The settings of UE4SS and its mods are there to be edited, so a changed one is not a
/// conflict: it stays as it is, and GummiHub stops managing it. Unless `answers` say otherwise.
pub fn respect_settings(
    game: &dyn Adapter,
    folder: &Path,
    record: &[ManagedFile],
    desired: Vec<DesiredFile>,
    answers: &BTreeMap<RelativePath, Resolution>,
) -> io::Result<Settled> {
    let known: BTreeMap<_, _> = record
        .iter()
        .map(|file| (&file.path, file.content))
        .collect();
    let mut settled = Settled {
        desired: Vec::new(),
        record: Vec::new(),
        resolutions: BTreeMap::new(),
        kept: Vec::new(),
    };
    let mut kept = BTreeSet::new();
    let paths = desired.iter().map(|file| (&file.path, Some(file.content)));
    let paths: BTreeMap<_, _> = known
        .keys()
        .map(|path| (*path, None))
        .chain(paths)
        .collect();
    for (path, wanted) in paths {
        if !game.is_settings(path) || answers.contains_key(path) {
            continue;
        }
        let place = path.under(folder);
        let present = match place.symlink_metadata() {
            Ok(metadata) if metadata.is_file() => true,
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(error) if error.kind() == io::ErrorKind::NotADirectory => continue,
            Err(error) => return Err(error),
            // The plan explains what is in the way.
            Ok(_) => continue,
        };
        let ours = known.get(path).copied();
        if !present {
            if ours.is_some() && wanted.is_some() {
                settled
                    .resolutions
                    .insert(path.clone(), Resolution::Proceed);
            }
        } else {
            let content = Some(fingerprint(&place)?);
            if ours.or(wanted) == content {
                continue;
            }
            if wanted.is_some() && wanted != content {
                settled.kept.push(path.clone());
            }
            settled
                .resolutions
                .insert(path.clone(), Resolution::KeepExternal);
            kept.insert(path.clone());
        }
    }
    settled.record = record
        .iter()
        .filter(|file| !kept.contains(&file.path))
        .cloned()
        .collect();
    settled.desired = desired
        .into_iter()
        .filter(|file| !kept.contains(&file.path))
        .collect();
    Ok(settled)
}

pub fn name_of(mods: &[Mod], content: Content) -> Option<&str> {
    mods.iter()
        .find(|m| {
            let mut files = m.versions.iter().flat_map(|version| &version.files);
            files.any(|file| file.content == content)
        })
        .map(|found| found.name.as_str())
}

pub fn view(library: &Library, settings: &Settings) -> Outcome<LibraryView> {
    let mods = library.catalog.mods()?;
    let origins = library.catalog.origins()?;
    let origin = |content: Content| origins.get(&content.sha256).map(OriginView::from);
    let profiles = library.catalog.profiles()?;
    let active_id = library.catalog.active_profile()?;
    let active = library.profile(active_id)?;
    let overlaps = library.catalog.overlaps(&active)?;
    let name = |id: ModId| {
        let found = mods.iter().find(|other| other.id == id);
        found.map(|other| other.name.clone()).unwrap_or_default()
    };
    let mut used: Vec<VersionId> = profiles
        .iter()
        .flat_map(|profile| profile.entries.iter().map(|entry| entry.version))
        .collect();
    let mut saved_in: Vec<(ModId, String)> = Vec::new();
    let mut profile_views = Vec::with_capacity(profiles.len());
    for profile in &profiles {
        let points = library.catalog.restore_points(profile.id)?;
        let saved: Vec<Content> = points
            .iter()
            .flat_map(|point| point.mods.iter().map(|m| m.content))
            .collect();
        let needed = |saved: &[Content], item: &ModVersion| {
            saved
                .iter()
                .any(|content| content.sha256 == item.content.sha256)
        };
        let missing: Vec<Content> = profile.missing.iter().map(|m| m.content).collect();
        for item in &mods {
            if item.versions.iter().any(|version| needed(&saved, version)) {
                saved_in.push((item.id, profile.name.clone()));
            }
            used.extend(
                item.versions
                    .iter()
                    .filter(|version| needed(&saved, version) || needed(&missing, version))
                    .map(|version| version.id),
            );
        }
        profile_views.push(ProfileView {
            id: profile.id.0,
            pack_id: profile.pack_id.clone(),
            name: profile.name.clone(),
            cover: profile.cover.clone(),
            played_at: profile.played_at,
            mods: library
                .catalog
                .references(profile.id)?
                .into_iter()
                .map(|reference| reference.name)
                .collect(),
            missing: library
                .lacking(profile.id)?
                .into_iter()
                .map(|reference| MissingView {
                    id: hex(&reference.content.sha256),
                    origin: origin(reference.content),
                    name: reference.name,
                    file_name: reference.file_name,
                    size: reference.content.size,
                })
                .collect(),
            restore_points: points
                .into_iter()
                .map(|point| RestorePointView {
                    id: point.id.0,
                    saved_at: point.saved_at,
                    applied: point.reason == RestoreReason::Applied,
                    mods: point.mods.into_iter().map(|m| m.name).collect(),
                })
                .collect(),
        });
    }

    let folder = detect(settings).folder;
    let record = folder
        .as_deref()
        .and_then(|folder| gummi_deployment::managed(folder).ok());
    let ((installed, kept_settings), external) = match (&folder, &record) {
        (Some(folder), Some(record)) => (
            compare(library, &mods, &active, folder, record),
            external_mods(adapter(library.game()), folder, record),
        ),
        _ => ((Installed::Unknown, Vec::new()), Vec::new()),
    };

    let loader = active.enabled().find_map(|entry| {
        let mut versions = mods.iter().flat_map(|item| &item.versions);
        let version = versions.find(|version| version.id == entry.version)?;
        let library = version.files.iter().find(|file| {
            let name = file.place.path.file_name();
            file.place.role == Role::Loader && name.eq_ignore_ascii_case("UE4SS.dll")
        });
        library.map(|file| file.content.sha256)
    });
    let problems = library.problems(&active)?;

    Ok(LibraryView {
        lacks_loader: loader::is_lacking(library, active_id)?,
        folder: library.root().display().to_string(),
        active_profile: active_id.0,
        profiles: profile_views,
        mods: mods
            .iter()
            .map(|item| {
                let entry = active.entries.iter().find(|entry| entry.mod_id == item.id);
                let place = active.enabled().position(|entry| entry.mod_id == item.id);
                ModView {
                    id: item.id.0,
                    name: item.name.clone(),
                    version: entry
                        .map(|entry| entry.version)
                        .or(item.versions.first().map(|version| version.id))
                        .map_or(0, |version| version.0),
                    enabled: place.is_some(),
                    priority: place.map(|place| place + 1),
                    versions: item
                        .versions
                        .iter()
                        .map(|version| VersionView {
                            origin: origin(version.content),
                            id: version.id.0,
                            file_name: version.file_name.clone(),
                            imported_at: version.imported_at,
                            size: version.content.size,
                            file_count: version.file_count,
                            for_this_game: version.for_this_game,
                            kind: kind_name(version),
                            number: version.manifest.as_ref().map(|m| m.version.clone()),
                            code: version
                                .code()
                                .take(MAX_LISTED_FILES)
                                .map(|file| file.place.path.to_string())
                                .collect(),
                            code_count: version.code().count(),
                            receives_friends: friends::receives(version),
                            has_libraries: version.is_native(),
                            allowed: version.allowed,
                            other_loader: loader.is_some()
                                && version.came_with.is_some()
                                && version.came_with != loader,
                            available: library.is_available(version),
                            removable: item.versions.len() > 1 && !used.contains(&version.id),
                        })
                        .collect(),
                    overlaps: overlaps
                        .iter()
                        .filter_map(|overlap| {
                            let (other, wins) = if overlap.winner == item.id {
                                (overlap.loser, true)
                            } else if overlap.loser == item.id {
                                (overlap.winner, false)
                            } else {
                                return None;
                            };
                            Some(OverlapView {
                                other: name(other),
                                wins,
                                combined: combines(&mods, &active, overlap),
                                count: overlap.files.len(),
                                files: overlap
                                    .files
                                    .iter()
                                    .take(MAX_LISTED_FILES)
                                    .cloned()
                                    .collect(),
                            })
                        })
                        .collect(),
                    profiles: profiles
                        .iter()
                        .filter(|p| p.enabled().any(|entry| entry.mod_id == item.id))
                        .map(|profile| profile.name.clone())
                        .collect(),
                    saved_in: saved_in
                        .iter()
                        .filter(|(id, _)| *id == item.id)
                        .map(|(_, profile)| profile.clone())
                        .collect(),
                }
            })
            .collect(),
        installed,
        kept_settings,
        external: external.iter().map(ToString::to_string).collect(),
        problems: problems
            .into_iter()
            .map(|problem| ProblemView::new(problem, &mods))
            .collect(),
    })
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn kind_name(version: &ModVersion) -> &'static str {
    if version.has(Role::Loader) {
        "loader"
    } else if version.has(Role::LoaderSettings) {
        "loaderSettings"
    } else if version.has(Role::ScriptLoader) {
        "scriptLoader"
    } else if version.has(Role::Script) {
        "code"
    } else {
        "content"
    }
}

/// Whether the mod with priority only changes parts of what the other one leaves.
fn combines(mods: &[Mod], active: &Profile, overlap: &Overlap) -> bool {
    let entry = active.enabled().find(|e| e.mod_id == overlap.winner);
    let version = entry.and_then(|entry| {
        let mut versions = mods.iter().flat_map(|item| &item.versions);
        versions.find(|version| version.id == entry.version)
    });
    version.is_some_and(|version| {
        let assets = version.files.iter();
        let mut assets = assets.filter(|file| file.place.role == Role::Asset);
        let is_shared = |file: &StoredFile| {
            let path = file.place.path.as_str().replace('\\', "/").to_lowercase();
            overlap.files.contains(&path)
        };
        version.has(Role::Recipe) && !assets.any(is_shared)
    })
}

fn compare(
    library: &Library,
    mods: &[Mod],
    active: &Profile,
    folder: &Path,
    record: &[ManagedFile],
) -> (Installed, Vec<String>) {
    let game = adapter(library.game());
    // Mods whose file is missing are marked in the list.
    let originals = Originals::new(game.originals(folder));
    let wanted = library.desired_files(active, &originals, |slot| game.destination(slot));
    let Ok(desired) = wanted else {
        return (Installed::Unknown, Vec::new());
    };
    let Ok(settled) = respect_settings(game, folder, record, desired, &BTreeMap::new()) else {
        return (Installed::Unknown, Vec::new());
    };
    let (desired, record) = (settled.desired, settled.record);
    let kept = settled.kept.iter().map(ToString::to_string).collect();
    if is_installed(game, folder, &record, &desired) {
        return (Installed::Same, kept);
    }
    // Each mod once, however many files it has.
    let mut other_games: Vec<_> = record
        .iter()
        .filter_map(|file| Some(game.other_owner(&file.path)?.id()))
        .collect();
    other_games.sort_unstable();
    other_games.dedup();
    let labels = |files: &mut dyn Iterator<Item = (Content, &RelativePath)>| {
        let mut names: Vec<String> = Vec::new();
        for (content, path) in files.filter(|(_, path)| !game.is_start_list(path)) {
            let name = name_of(mods, content).unwrap_or(path.file_name());
            if !names.iter().any(|known| known == name) {
                names.push(name.to_owned());
            }
        }
        names
    };
    let added: Vec<_> = desired
        .iter()
        .rev()
        .filter(|file| !record.iter().any(|old| old.content == file.content))
        .collect();
    let gone = record
        .iter()
        .filter(|old| !desired.iter().any(|file| file.content == old.content))
        // This library cannot name the mods of another game.
        .filter(|old| other_games.is_empty() || name_of(mods, old.content).is_some());
    let removed = labels(&mut gone.map(|old| (old.content, &old.path)));
    let entering = labels(&mut added.iter().map(|file| (file.content, &file.path)));
    let installed = Installed::Different {
        rearranged: entering.is_empty() && removed.is_empty() && other_games.is_empty(),
        bytes: added.iter().map(|file| file.content.size).sum(),
        added: entering,
        removed,
        other_games,
    };
    (installed, kept)
}

fn external_mods(game: &dyn Adapter, folder: &Path, record: &[ManagedFile]) -> Vec<RelativePath> {
    let own: Vec<_> = record.iter().map(|file| file.path.clone()).collect();
    game.unrecognised_files(folder, &own)
        .map(|files| game.external_mods(folder, &files))
        .unwrap_or_default()
}

/// Runs a change on the library and returns the state after it.
pub async fn change<T: Send + 'static>(
    file: State<'_, SettingsFile>,
    work: impl FnOnce(&mut Library, &Settings) -> Outcome<T> + Send + 'static,
) -> Outcome<(T, LibraryView)> {
    let path = file.0.clone();
    in_background(move || {
        let mut library = open_library(&path)?;
        let settings = load_settings(&path).map_err(|e| Failure::new("settings", e))?;
        let result = work(&mut library, &settings)?;
        Ok((result, view(&library, &settings)?))
    })
    .await
}

pub async fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> Outcome<T> + Send + 'static,
) -> Outcome<T> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| Failure::new("other", error))?
}

#[tauri::command]
pub async fn load_library(file: State<'_, SettingsFile>) -> Outcome<LibraryView> {
    Ok(change(file, |_, _| Ok(())).await?.1)
}

/// How the mods of each game are downloaded.
fn file_types(settings_file: &Path) -> (&'static str, &'static [&'static str]) {
    match load_settings(settings_file)
        .unwrap_or_default()
        .game
        .family()
    {
        Family::Unreal => ("PAK, ZIP", &["pak", "zip"]),
        Family::OpenKh => ("ZIP, Lua", &["zip", "lua"]),
    }
}

/// Files with mods or a folder with an unpacked one. Empty if the user closes the picker.
pub fn pick(
    app: &AppHandle,
    window: &WebviewWindow,
    title: String,
    folder: bool,
    settings_file: &Path,
) -> Vec<PathBuf> {
    let (name, extensions) = file_types(settings_file);
    let dialog = app.dialog().file().set_title(title).set_parent(window);
    let picked = if folder {
        dialog.blocking_pick_folder().map(|folder| vec![folder])
    } else {
        dialog.add_filter(name, extensions).blocking_pick_files()
    };
    let picked = picked.unwrap_or_default().into_iter();
    picked.filter_map(|path| path.into_path().ok()).collect()
}

/// Returns `None` when the user closes the picker without choosing.
#[tauri::command]
pub async fn import_mods(
    app: AppHandle,
    window: WebviewWindow,
    file: State<'_, SettingsFile>,
    title: String,
    folder: bool,
) -> Outcome<Option<ImportReport>> {
    let path = file.0.clone();
    let picked = in_background(move || Ok(pick(&app, &window, title, folder, &path))).await?;
    if picked.is_empty() {
        return Ok(None);
    }
    Ok(Some(import(file, picked, None).await?))
}

/// `origin` is where the user says that the files are from.
pub async fn import(
    file: State<'_, SettingsFile>,
    sources: Vec<PathBuf>,
    origin: Option<Origin>,
) -> Outcome<ImportReport> {
    let ((imported, failures), library) = change(file, move |library, _| {
        let mut imported = Vec::new();
        let mut failures = Vec::new();
        for source in sources {
            match library.import(&source) {
                Ok(found) => {
                    if let Some(origin) = &origin {
                        note_origin(library, &found, origin)?;
                    }
                    let found = found.into_iter();
                    imported.extend(found.map(|item| ImportedMod::new(file_name(&source), item)));
                }
                Err(error) => failures.push(FailedFile {
                    file: file_name(&source),
                    failure: error.into(),
                }),
            }
        }
        Ok((imported, failures))
    })
    .await?;
    Ok(ImportReport {
        imported,
        failures,
        library,
    })
}

/// Remembers where the mods of a file are from. A UE4SS that comes with a mod is not from its
/// project, and what is known of an exact file is worth more than where else it was.
pub fn note_origin(library: &mut Library, found: &[Imported], origin: &Origin) -> Outcome<()> {
    let mods = library.catalog.mods()?;
    let origins = library.catalog.origins()?;
    let is_loader = |item: &&Imported| {
        let mut versions = mods.iter().flat_map(|known| &known.versions);
        let version = versions.find(|version| version.content == item.content);
        version.is_some_and(|v| v.has(Role::Loader) || v.has(Role::LoaderSettings))
    };
    let only_loader = found.iter().all(|item| is_loader(&item));
    for item in found.iter().filter(|item| only_loader || !is_loader(item)) {
        let exact = origins.get(&item.content.sha256).is_some_and(|known| {
            // The network has reviewed that same file, and says when there is another.
            origin.provider() != Provider::Network
                && known.seen
                && known.origin.release().is_some()
                && !known
                    .origin
                    .is_same_project(origin.provider(), origin.project())
        });
        if !exact {
            library
                .catalog
                .set_origin(item.content.sha256, origin, true)?;
        }
    }
    Ok(())
}

/// Brings in the PAKs that were installed by hand. They stay where they are until the
/// profile is applied, but from then on GummiHub manages them.
#[tauri::command]
pub async fn adopt_external_mods(file: State<'_, SettingsFile>) -> Outcome<ImportReport> {
    let ((imported, failures), library) = change(file, |library, settings| {
        let folder = detect(settings)
            .folder
            .ok_or_else(|| Failure::new("outdated", "there is no installation"))?;
        // First, so nothing is imported if the installation cannot be managed now.
        let mut deployment = Deployment::open(&folder).map_err(|error| {
            let ours = matches!(error, DeployError::Busy) && is_launch_pending();
            let reason = if ours {
                LAUNCH_PENDING
            } else {
                "installationUnavailable"
            };
            Failure::new(reason, error)
        })?;
        let record = gummi_deployment::managed(&folder)
            .map_err(|error| Failure::new("installationUnavailable", error))?;
        let mut imported = Vec::new();
        let mut failures = Vec::new();
        // In this order the last one ends up first, as it was for the game.
        for path in external_mods(adapter(library.game()), &folder, &record) {
            let brought_in = library
                .import(&path.under(&folder))
                .map_err(Failure::from)
                .and_then(|mut found| {
                    let result = found
                        .pop()
                        .ok_or_else(|| Failure::new("outdated", "the file is gone"))?;
                    let adopted = deployment
                        .adopt(&[(path.clone(), result.content)])
                        .map_err(|error| Failure::new("installationUnavailable", error))?;
                    if adopted == 0 {
                        return Err(Failure::new("outdated", "the file changed meanwhile"));
                    }
                    Ok(result)
                });
            match brought_in {
                Ok(result) => imported.push(ImportedMod::new(path.to_string(), result)),
                Err(failure) => failures.push(FailedFile {
                    file: path.to_string(),
                    failure,
                }),
            }
        }
        Ok((imported, failures))
    })
    .await?;
    Ok(ImportReport {
        imported,
        failures,
        library,
    })
}

#[tauri::command]
pub async fn update_mod(
    app: AppHandle,
    window: WebviewWindow,
    file: State<'_, SettingsFile>,
    mod_id: i64,
    title: String,
) -> Outcome<Option<LibraryView>> {
    let path = file.0.clone();
    let picked = in_background(move || {
        let (name, extensions) = file_types(&path);
        Ok(app
            .dialog()
            .file()
            .set_title(title)
            .set_parent(&window)
            .add_filter(name, extensions)
            .blocking_pick_file())
    })
    .await?;
    let Some(source) = picked.and_then(|file| file.into_path().ok()) else {
        return Ok(None);
    };
    let (_, library) = change(file, move |library, _| {
        Ok(library.update(ModId(mod_id), &source)?)
    })
    .await?;
    Ok(Some(library))
}

/// The user has seen what code it has and wants it to run. Only for this version.
#[tauri::command]
pub async fn allow_mod(
    file: State<'_, SettingsFile>,
    profile: i64,
    mod_id: i64,
    version: i64,
) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        let (profile, mod_id) = (ProfileId(profile), ModId(mod_id));
        let version = VersionId(version);
        library.catalog.use_version(profile, mod_id, version)?;
        library.catalog.allow(version)?;
        library.catalog.set_enabled(profile, mod_id, true)?;
        loader::turn_on(library, profile, mod_id)
    };
    Ok(change(file, work).await?.1)
}

#[tauri::command]
pub async fn rename_mod(
    file: State<'_, SettingsFile>,
    mod_id: i64,
    name: String,
) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        Ok(library.catalog.rename_mod(ModId(mod_id), &name)?)
    };
    Ok(change(file, work).await?.1)
}

#[tauri::command]
pub async fn remove_mod(file: State<'_, SettingsFile>, mod_id: i64) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| Ok(library.remove_mod(ModId(mod_id))?);
    Ok(change(file, work).await?.1)
}

#[tauri::command]
pub async fn remove_version(file: State<'_, SettingsFile>, version: i64) -> Outcome<LibraryView> {
    let work =
        move |library: &mut Library, _: &Settings| Ok(library.remove_version(VersionId(version))?);
    Ok(change(file, work).await?.1)
}

/// The profile travels with the request so that a late click never changes another one.
#[tauri::command]
pub async fn set_mod_enabled(
    file: State<'_, SettingsFile>,
    profile: i64,
    mod_id: i64,
    enabled: bool,
) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        let profile = ProfileId(profile);
        library
            .catalog
            .set_enabled(profile, ModId(mod_id), enabled)?;
        // Whoever turns UE4SS off does not want it back.
        if enabled {
            loader::turn_on(library, profile, ModId(mod_id))?;
        }
        Ok(())
    };
    Ok(change(file, work).await?.1)
}

#[tauri::command]
pub async fn use_mod_version(
    file: State<'_, SettingsFile>,
    profile: i64,
    mod_id: i64,
    version: i64,
) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        Ok(library
            .catalog
            .use_version(ProfileId(profile), ModId(mod_id), VersionId(version))?)
    };
    Ok(change(file, work).await?.1)
}

#[tauri::command]
pub async fn set_mod_priority(
    file: State<'_, SettingsFile>,
    profile: i64,
    mod_id: i64,
    priority: usize,
) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        let place = priority.saturating_sub(1);
        Ok(library
            .catalog
            .set_priority(ProfileId(profile), ModId(mod_id), place)?)
    };
    Ok(change(file, work).await?.1)
}

#[tauri::command]
pub async fn activate_profile(file: State<'_, SettingsFile>, profile: i64) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        Ok(library.catalog.activate_profile(ProfileId(profile))?)
    };
    Ok(change(file, work).await?.1)
}

#[tauri::command]
pub async fn create_profile(
    file: State<'_, SettingsFile>,
    name: String,
    copy_of: Option<i64>,
) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        Ok(library
            .catalog
            .create_profile(&name, copy_of.map(ProfileId))?)
    };
    Ok(change(file, work).await?.1)
}

#[tauri::command]
pub async fn rename_profile(
    file: State<'_, SettingsFile>,
    profile: i64,
    name: String,
) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        Ok(library.catalog.rename_profile(ProfileId(profile), &name)?)
    };
    Ok(change(file, work).await?.1)
}

#[tauri::command]
pub async fn remove_profile(file: State<'_, SettingsFile>, profile: i64) -> Outcome<LibraryView> {
    let work = move |library: &mut Library, _: &Settings| {
        Ok(library.catalog.remove_profile(ProfileId(profile))?)
    };
    Ok(change(file, work).await?.1)
}

/// Moves the library, or starts using the one that is already in the chosen folder. When the
/// current one cannot be opened, an empty one is only started if the user asked for that.
#[tauri::command]
pub async fn move_library(
    app: AppHandle,
    window: WebviewWindow,
    file: State<'_, SettingsFile>,
    title: String,
    start_empty: bool,
) -> Outcome<Option<MoveReport>> {
    let path = file.0.clone();
    in_background(move || {
        let picked = app
            .dialog()
            .file()
            .set_title(title)
            .set_parent(&window)
            .blocking_pick_folder();
        let Some(picked) = picked.and_then(|folder| folder.into_path().ok()) else {
            return Ok(None);
        };
        let settings = load_settings(&path).map_err(|e| Failure::new("settings", e))?;
        // The game would load every mod in the library, and none could be turned off.
        if let Some(game) = detect(&settings).folder
            && let (Ok(game), Ok(place)) = (game.canonicalize(), picked.canonicalize())
            && place.starts_with(game)
        {
            return Err(Failure::new("insideGame", picked.display()));
        }
        let holds_library = picked.join(CATALOG).is_file();
        let is_empty = picked
            .read_dir()
            .is_ok_and(|mut entries| entries.next().is_none());
        let target = if holds_library || is_empty {
            picked
        } else {
            picked.join(FOLDER_NAME)
        };
        let switch = |folder: &Path| {
            SettingsStore::open(&path)
                .and_then(|store| store.set_library_folder(settings.game, folder))
                .map_err(LibraryError::from)
        };
        let result = match open_library(&path) {
            Ok(library) if library.root() == target => "moved",
            Ok(library) => match library.relocate(&target, switch)? {
                Relocation::Moved => "moved",
                Relocation::Adopted => "adopted",
            },
            // The current one cannot be used, so there is nothing to move.
            Err(_) => {
                let existed = target.join(CATALOG).is_file();
                if !existed && !start_empty {
                    return Err(Failure::new("notALibrary", target.display()));
                }
                Library::open(&target, settings.game)?.catalog.ask_again()?;
                switch(&target)?;
                if existed { "adopted" } else { "started" }
            }
        };
        let library = open_library(&path)?;
        let settings = load_settings(&path).map_err(|e| Failure::new("settings", e))?;
        Ok(Some(MoveReport {
            result,
            library: view(&library, &settings)?,
        }))
    })
    .await
}

pub fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn edited_settings_stay_and_untouched_ones_follow_the_mod() {
        let game = tempfile::tempdir().unwrap();
        let folder = r"KINGDOM HEARTS III\Binaries\Win64\ue4ss\Mods\Menus";
        let content = |text: &str| gummi_storage::read_content(&mut text.as_bytes()).unwrap();
        let path = |name: &str| RelativePath::parse(&format!(r"{folder}\{name}")).unwrap();
        let wanted = |name: &str, text: &str| DesiredFile {
            path: path(name),
            content: content(text),
            source: PathBuf::new(),
        };
        let managed = |name: &str, text: &str| ManagedFile {
            path: path(name),
            content: content(text),
            original: None,
        };
        fs::create_dir_all(game.path().join(folder)).unwrap();
        for (name, text) in [
            ("edited.ini", "mine"),
            ("untouched.ini", "1"),
            ("left.ini", "mine"),
            (r"main.lua", "altered"),
        ] {
            fs::write(path(name).under(game.path()), text).unwrap();
        }
        let record = [
            managed("edited.ini", "1"),
            managed("untouched.ini", "1"),
            managed("deleted.ini", "1"),
            managed("main.lua", "1"),
        ];
        let desired = [
            "edited.ini",
            "untouched.ini",
            "deleted.ini",
            "left.ini",
            "main.lua",
        ];
        let desired = desired.map(|name| wanted(name, "2")).to_vec();
        let rules = adapter(Game::KingdomHearts3);
        let settled =
            respect_settings(rules, game.path(), &record, desired, &BTreeMap::new()).unwrap();
        assert_eq!(settled.kept, [path("edited.ini"), path("left.ini")]);
        let names = |paths: &mut dyn Iterator<Item = &RelativePath>| -> Vec<String> {
            paths.map(|path| path.file_name().to_owned()).collect()
        };
        let desired = names(&mut settled.desired.iter().map(|file| &file.path));
        assert_eq!(desired, ["untouched.ini", "deleted.ini", "main.lua"]);
        let answers = settled.resolutions;
        assert_eq!(
            answers.get(&path("edited.ini")),
            Some(&Resolution::KeepExternal)
        );
        assert_eq!(
            answers.get(&path("left.ini")),
            Some(&Resolution::KeepExternal)
        );
        assert_eq!(
            answers.get(&path("deleted.ini")),
            Some(&Resolution::Proceed)
        );
        // Altered code is still a conflict that the user has to settle.
        assert_eq!(answers.get(&path("main.lua")), None);
    }
}
