use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use gummi_core::{
    BuildId, Detection, FileCheck, GameNames, GameSession, InstallState, LocationSource, ModId,
    PathError, PlatformRecord, RelativePath, Role, Slot, SteamStatus,
};

use crate::steam::{self, AppManifest, SteamFileError};

/// "KINGDOM HEARTS III + Re Mind (DLC)" on Steam.
const APP_ID: u32 = 2_552_450;
const FOLDER_NAME: &str = "KINGDOM HEARTS III";
const EXECUTABLE: &str = "KINGDOM HEARTS III.exe";
const PAKS: &str = r"KINGDOM HEARTS III\Content\Paks";
const BINARIES: &str = r"KINGDOM HEARTS III\Binaries\Win64";
const MODS: &str = r"KINGDOM HEARTS III\Content\Paks\~GummiHub";
const MAX_SLUG: usize = 40;
pub const NAMES: GameNames = GameNames {
    project: "KINGDOM HEARTS III",
    loader_settings: "Kingdom Hearts 3",
};
/// Windows looks for this library next to the executable first, and UE4SS starts from it.
const LOADER_ENTRY: &str = r"KINGDOM HEARTS III\Binaries\Win64\dwmapi.dll";
const LOADER: &str = r"KINGDOM HEARTS III\Binaries\Win64\ue4ss";

/// What the game ships next to its executable. Note xinput1_3.dll: loaders often use that
/// name, but here it is original.
const ORIGINAL_BINARIES: [&str; 13] = [
    EXECUTABLE,
    "concrt140.dll",
    "dbghelp.dll",
    "msvcp140.dll",
    "msvcp140_1.dll",
    "msvcp140_2.dll",
    "ucrtbase.dll",
    "vccorlib140.dll",
    "vcruntime140.dll",
    "X3DAudio1_7.dll",
    "XAPOFX1_5.dll",
    "XAudio2_7.dll",
    "xinput1_3.dll",
];
const REQUIRED_FILES: [&str; 2] = [
    r"KINGDOM HEARTS III\Binaries\Win64\KINGDOM HEARTS III.exe",
    r"KINGDOM HEARTS III\Content\Paks\pakchunk0-WindowsNoEditor.pak",
];
/// Builds checked by hand inside the game. Empty until the first one is validated.
const VERIFIED_BUILDS: &[BuildId] = &[];

const ERROR_SHARING_VIOLATION: i32 = 32;

/// Locates Kingdom Hearts III. A folder chosen by the user takes precedence over Steam.
pub fn detect(steam_root: Option<&Path>, chosen: Option<&Path>) -> Detection {
    let steam = steam::inspect_client(steam_root);
    let (source, folder, state) = match chosen {
        Some(folder) => (
            LocationSource::Manual,
            Some(folder.to_owned()),
            assess_chosen(folder),
        ),
        None => {
            let (folder, state) = search_libraries(&steam);
            (LocationSource::Automatic, folder, state)
        }
    };
    Detection {
        steam,
        source,
        folder,
        state,
    }
}

pub fn session() -> GameSession {
    steam::session(APP_ID, EXECUTABLE)
}

/// The client that would run exactly this installation. Steam launches its own registered
/// copy, so a folder outside its libraries cannot be launched.
pub fn launcher(detection: &Detection) -> Option<&Path> {
    let playable = matches!(
        detection.state,
        InstallState::Ready { .. } | InstallState::UnverifiedVersion { .. }
    );
    let (
        SteamStatus::Found {
            root, libraries, ..
        },
        Some(folder),
        true,
    ) = (&detection.steam, &detection.folder, playable)
    else {
        return None;
    };
    let library = folder.ancestors().nth(3)?;
    libraries
        .iter()
        .any(|known| steam::same_location(&known.path, library))
        .then_some(root)
}

pub fn launch(client_root: &Path) -> io::Result<()> {
    steam::launch(client_root, APP_ID)
}

/// What Steam shows for the game: `name` is one of its files, or `None` for the icon.
pub fn artwork(client_root: &Path, name: Option<&str>) -> Option<PathBuf> {
    steam::artwork(client_root, APP_ID, name)
}

/// Names of files and folders the game does not ship, in the places mods and loaders use.
/// They may be mods, leftovers or files of a game version GummiHub does not know.
/// Files in `managed` are GummiHub's own and are left out. Links are listed, not followed.
pub fn unrecognised_files(folder: &Path, managed: &[RelativePath]) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut pending = vec![PathBuf::from(PAKS)];
    while let Some(place) = pending.pop() {
        for entry in fs::read_dir(folder.join(&place))? {
            let entry = entry?;
            let path = place.join(entry.file_name());
            let kind = entry.file_type()?;
            if kind.is_dir() {
                // The game loads PAKs from any folder in here.
                pending.push(path);
            } else if !(kind.is_file()
                && (is_original_pak(&path)
                    || relative(&path).is_some_and(|p| managed.contains(&p))))
            {
                found.push(path);
            }
        }
    }
    let mut loader = false;
    for entry in fs::read_dir(folder.join(BINARIES))? {
        let entry = entry?;
        let name = entry.file_name();
        let path = Path::new(BINARIES).join(&name);
        if relative(&path).is_some_and(|path| managed.contains(&path)) {
            continue;
        }
        if path.as_os_str().eq_ignore_ascii_case(LOADER) && entry.file_type()?.is_dir() {
            loader = true;
            continue;
        }
        let original =
            entry.file_type()?.is_file() && name.to_str().is_some_and(is_original_binary);
        if !original {
            found.push(path);
        }
    }
    if loader {
        let entry = Path::new(LOADER_ENTRY);
        let someone_elses = found
            .iter()
            .any(|path| path.as_os_str().eq_ignore_ascii_case(entry));
        if someone_elses {
            found.push(LOADER.into());
        } else {
            find_code(folder, managed, &mut found)?;
        }
    }
    found.sort();
    Ok(found)
}

/// The library that starts UE4SS with the game.
pub fn is_loader(path: &RelativePath) -> bool {
    RelativePath::parse(LOADER_ENTRY).is_ok_and(|entry| *path == entry)
}

/// Code next to UE4SS that is not in `managed`. It does nothing until UE4SS starts.
pub fn unlisted_code(folder: &Path, managed: &[RelativePath]) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    match fs::symlink_metadata(folder.join(LOADER)) {
        Ok(metadata) if metadata.is_dir() => find_code(folder, managed, &mut found)?,
        Err(error) if !is_absent(&error) => return Err(error),
        _ => {}
    }
    found.sort();
    Ok(found)
}

/// UE4SS leaves records and settings behind that do nothing by themselves. Only what could run
/// is worth mentioning.
fn find_code(folder: &Path, managed: &[RelativePath], found: &mut Vec<PathBuf>) -> io::Result<()> {
    let mut pending = vec![PathBuf::from(LOADER)];
    while let Some(place) = pending.pop() {
        for entry in fs::read_dir(folder.join(&place))? {
            let entry = entry?;
            let path = place.join(entry.file_name());
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            let runs = path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("dll") || e.eq_ignore_ascii_case("lua"));
            if (runs || !kind.is_file()) && !relative(&path).is_some_and(|p| managed.contains(&p)) {
                found.push(path);
            }
        }
    }
    Ok(())
}

/// Which of the unrecognised files are PAKs that GummiHub could manage.
pub fn external_paks(folder: &Path, unrecognised: &[PathBuf]) -> Vec<RelativePath> {
    unrecognised
        .iter()
        .filter(|path| {
            path.starts_with(PAKS)
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("pak"))
                && fs::symlink_metadata(folder.join(path)).is_ok_and(|m| m.is_file())
        })
        .filter_map(|path| relative(path))
        .collect()
}

fn relative(path: &Path) -> Option<RelativePath> {
    RelativePath::parse(path.to_str()?).ok()
}

/// The only folder where GummiHub puts mods. It is not the usual `~mods` so that it never
/// mixes with other people's files or follows a link they may have there.
pub fn mods_folder() -> Result<RelativePath, PathError> {
    RelativePath::parse(MODS)
}

/// Every place where GummiHub can write.
pub fn allowed_places() -> Result<Vec<RelativePath>, PathError> {
    [MODS, LOADER, LOADER_ENTRY]
        .into_iter()
        .map(RelativePath::parse)
        .collect()
}

/// Where a file of a mod goes.
pub fn destination(slot: &Slot<'_>) -> Result<RelativePath, PathError> {
    let path = &slot.file.place.path;
    match slot.file.place.role {
        Role::Pak => mod_path(slot.rank, slot.mod_id, slot.name, slot.part),
        Role::Script => RelativePath::parse(&format!(r"{LOADER}\Mods\{path}")),
        Role::Loader => RelativePath::parse(&format!(r"{BINARIES}\{path}")),
        Role::LoaderSettings => RelativePath::parse(&format!(r"{LOADER}\{path}")),
    }
}

/// The list of mods that UE4SS starts. GummiHub writes it, so no mod brings it.
pub fn is_start_list(path: &RelativePath) -> bool {
    let list = RelativePath::parse(&format!(r"{LOADER}\Mods\mods.txt"));
    list.is_ok_and(|list| *path == list)
}

/// Settings of UE4SS or its mods, which people edit by hand and mods write themselves.
/// Their changes are kept. The list of mods to start is GummiHub's.
pub fn is_settings(path: &RelativePath) -> bool {
    const EXTENSIONS: [&str; 8] = ["ini", "json", "cfg", "toml", "txt", "xml", "yaml", "yml"];
    let extension = Path::new(path.file_name()).extension();
    let inside = RelativePath::parse(LOADER).is_ok_and(|loader| path.is_inside(&loader));
    inside
        && !is_start_list(path)
        && extension.is_some_and(|found| {
            EXTENSIONS
                .iter()
                .any(|known| found.eq_ignore_ascii_case(known))
        })
}

/// Where the game keeps the saved games of each Steam account of this computer, by account.
/// Everything in the folder of an account is copied to the Steam cloud.
pub fn save_folders(documents: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let root = documents.join(r"My Games\KINGDOM HEARTS III\Steam");
    let entries = match fs::read_dir(&root) {
        Err(error) if is_absent(&error) => return Ok(Vec::new()),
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
            found.push((account.to_owned(), entry.path().join("SaveGames")));
        }
    }
    found.sort();
    Ok(found)
}

/// Where a PAK goes. When two PAKs contain the same file the game uses the one whose name
/// comes later, and those ending in `_P` go before the game's own. The id tells apart mods
/// with the same name.
fn mod_path(rank: usize, id: ModId, name: &str, part: usize) -> Result<RelativePath, PathError> {
    // No underscores: a number between them would change the priority.
    let mut slug = String::new();
    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
        if slug.len() == MAX_SLUG {
            break;
        }
    }
    let slug = slug.trim_end_matches('-');
    let slug = if slug.is_empty() { "mod" } else { slug };
    let part = if part == 0 {
        String::new()
    } else {
        format!("-p{part}")
    };
    RelativePath::parse(&format!(r"{MODS}\{rank:04}-{slug}{part}-{}_P.pak", id.0))
}

/// The mod that a PAK in GummiHub's folder belongs to, whatever its rank was then.
pub fn mod_at(path: &RelativePath) -> Option<ModId> {
    let name = path.file_name().strip_suffix("_P.pak")?;
    let (_, id) = name.rsplit_once('-')?;
    let ours = path.is_inside(&mods_folder().ok()?);
    ours.then(|| id.parse().ok().map(ModId))?
}

/// `pakchunk<n>[_s<part>]-WindowsNoEditor[_0_P].pak`, only with the numbers the game uses:
/// that is also the default name of a package made with Unreal's tools.
fn is_original_pak(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    if path.parent() != Some(Path::new(PAKS)) {
        return false;
    }
    let Some((chunk, "" | "_0_P")) = name
        .strip_prefix("pakchunk")
        .and_then(|rest| rest.strip_suffix(".pak"))
        .and_then(|rest| rest.split_once("-WindowsNoEditor"))
    else {
        return false;
    };
    let part_up_to = |part: &str, last: u32| {
        part.parse()
            .is_ok_and(|number: u32| (1..=last).contains(&number) && number.to_string() == part)
    };
    match chunk.split_once("_s") {
        None => matches!(chunk, "0" | "1"),
        Some(("0", part)) => part_up_to(part, 7),
        Some(("1", part)) => part_up_to(part, 61),
        Some(_) => false,
    }
}

fn is_original_binary(name: &str) -> bool {
    let is_windows_runtime = name.starts_with("api-ms-win-") && name.ends_with(".dll");
    is_windows_runtime
        || ORIGINAL_BINARIES
            .iter()
            .any(|original| original.eq_ignore_ascii_case(name))
}

fn search_libraries(steam: &SteamStatus) -> (Option<PathBuf>, InstallState) {
    let SteamStatus::Found { libraries, .. } = steam else {
        return (None, InstallState::NotFound);
    };
    libraries
        .iter()
        .filter(|library| library.available)
        .filter_map(|library| assess_library(&library.path.join("steamapps")))
        .max_by_key(|(_, state)| state.usability())
        .map_or((None, InstallState::NotFound), |(folder, state)| {
            (Some(folder), state)
        })
}

fn assess_library(steamapps: &Path) -> Option<(PathBuf, InstallState)> {
    let default_folder = steamapps.join("common").join(FOLDER_NAME);
    match AppManifest::read(steamapps, APP_ID) {
        Ok(Some(manifest)) => {
            let folder = manifest.folder(steamapps);
            let state = assess(&folder, Some(manifest.into_record()));
            (state != InstallState::NotFound).then_some((folder, state))
        }
        // Without a record only a complete copy is worth reporting; leftovers are not a game.
        Ok(None) => {
            let state = assess(&default_folder, None);
            (state == InstallState::UnknownToPlatform).then_some((default_folder, state))
        }
        Err(error) => Some((default_folder, manifest_failure(steamapps, &error))),
    }
}

fn assess_chosen(folder: &Path) -> InstallState {
    match manifest_for(folder) {
        Ok(record) => assess(folder, record),
        Err(state) => state,
    }
}

/// A folder inside `steamapps\common` has its manifest two levels up, even when the
/// library is not registered in the local Steam client.
fn manifest_for(folder: &Path) -> Result<Option<PlatformRecord>, InstallState> {
    let Some((name, steamapps)) = folder
        .file_name()
        .zip(folder.parent().and_then(Path::parent))
    else {
        return Ok(None);
    };
    match AppManifest::read(steamapps, APP_ID) {
        Ok(manifest) => Ok(manifest
            .filter(|manifest| name.to_str().is_some_and(|name| manifest.describes(name)))
            .map(AppManifest::into_record)),
        Err(error) => Err(manifest_failure(steamapps, &error)),
    }
}

fn manifest_failure(steamapps: &Path, error: &SteamFileError) -> InstallState {
    let path = AppManifest::path(steamapps, APP_ID);
    match error {
        SteamFileError::Io(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            InstallState::AccessDenied { path }
        }
        error => InstallState::Unreadable {
            path,
            detail: error.to_string(),
        },
    }
}

fn assess(folder: &Path, record: Option<PlatformRecord>) -> InstallState {
    InstallState::assess(record, VERIFIED_BUILDS, || inspect_files(folder))
}

fn inspect_files(folder: &Path) -> FileCheck {
    match fs::metadata(folder) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => return FileCheck::FolderMissing,
        Err(error) => {
            return if is_absent(&error) {
                FileCheck::FolderMissing
            } else {
                failure(folder.to_owned(), &error)
            };
        }
    }
    let mut missing = Vec::new();
    for relative in REQUIRED_FILES {
        let path = folder.join(relative);
        match has_content(&path) {
            Ok(true) => {}
            Ok(false) => missing.push(relative.into()),
            Err(error) if is_absent(&error) => missing.push(relative.into()),
            Err(error) => return failure(path, &error),
        }
    }
    if missing.is_empty() {
        FileCheck::Complete
    } else {
        FileCheck::Incomplete(missing)
    }
}

/// Opens the file because Windows can report metadata for files the user cannot read.
fn has_content(path: &Path) -> io::Result<bool> {
    let metadata = match File::open(path) {
        Ok(file) => file.metadata()?,
        // Another program holds the file, so it exists and its metadata is enough.
        Err(error) if error.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => fs::metadata(path)?,
        Err(error) => return Err(error),
    };
    Ok(metadata.is_file() && metadata.len() > 0)
}

fn is_absent(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

fn failure(path: PathBuf, error: &io::Error) -> FileCheck {
    if error.kind() == io::ErrorKind::PermissionDenied {
        FileCheck::AccessDenied(path)
    } else {
        FileCheck::Failed {
            path,
            detail: error.to_string(),
        }
    }
}
