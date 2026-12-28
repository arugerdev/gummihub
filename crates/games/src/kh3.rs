use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gummi_core::{ModId, PathError, RelativePath, Role, Slot};

use crate::Adapter;
use crate::installation::{SteamGame, is_absent};

pub struct KingdomHearts3;

impl Adapter for KingdomHearts3 {
    fn steam(&self) -> &'static SteamGame {
        &STEAM
    }

    fn unrecognised_files(
        &self,
        folder: &Path,
        managed: &[RelativePath],
    ) -> io::Result<Vec<PathBuf>> {
        unrecognised_files(folder, managed)
    }

    fn unlisted_code(&self, folder: &Path, managed: &[RelativePath]) -> io::Result<Vec<PathBuf>> {
        unlisted_code(folder, managed)
    }

    fn external_mods(&self, folder: &Path, unrecognised: &[PathBuf]) -> Vec<RelativePath> {
        external_paks(folder, unrecognised)
    }

    fn allowed_places(&self) -> Result<Vec<RelativePath>, PathError> {
        allowed_places()
    }

    fn destination(&self, slot: &Slot<'_>) -> Result<RelativePath, PathError> {
        destination(slot)
    }

    fn mod_at(&self, path: &RelativePath) -> Option<ModId> {
        mod_at(path)
    }

    fn is_loader(&self, path: &RelativePath) -> bool {
        is_loader(path)
    }

    fn is_start_list(&self, path: &RelativePath) -> bool {
        is_start_list(path)
    }

    fn is_settings(&self, path: &RelativePath) -> bool {
        is_settings(path)
    }

    fn save_folders(&self, documents: &Path) -> io::Result<Vec<(String, PathBuf)>> {
        save_folders(documents)
    }
}

const EXECUTABLE: &str = "KINGDOM HEARTS III.exe";
const PAKS: &str = r"KINGDOM HEARTS III\Content\Paks";
const BINARIES: &str = r"KINGDOM HEARTS III\Binaries\Win64";
const MODS: &str = r"KINGDOM HEARTS III\Content\Paks\~GummiHub";
const MAX_SLUG: usize = 40;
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
/// "KINGDOM HEARTS III + Re Mind (DLC)" on Steam.
pub const STEAM: SteamGame = SteamGame {
    app_id: 2_552_450,
    folder: "KINGDOM HEARTS III",
    executable: EXECUTABLE,
    required_files: &[
        r"KINGDOM HEARTS III\Binaries\Win64\KINGDOM HEARTS III.exe",
        r"KINGDOM HEARTS III\Content\Paks\pakchunk0-WindowsNoEditor.pak",
    ],
    verified_builds: &[],
};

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
