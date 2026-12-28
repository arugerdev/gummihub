//! 0.2 Birth by Sleep -A fragmentary passage-, which Steam sells in the same folder as Dream Drop
//! Distance. It is made with Unreal Engine, so its mods are PAKs, like those of KH3.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gummi_core::{Game, ModId, PathError, RelativePath, Slot};

use crate::collection::{self, PROLOGUE};
use crate::installation::{SteamGame, is_absent};
use crate::{Adapter, kh3};

pub struct FragmentaryPassage;

pub const EXECUTABLE: &str = "KINGDOM HEARTS 0.2 Birth by Sleep.exe";
const PAKS: &str = r"KINGDOM HEARTS 0.2 Birth by Sleep\Content\Paks";
const BINARIES: &str = r"KINGDOM HEARTS 0.2 Birth by Sleep\Binaries\Win64";
const MODS: &str = r"KINGDOM HEARTS 0.2 Birth by Sleep\Content\Paks\~GummiHub";
/// What the packages of the game have in their names.
const ORIGINAL_PAK: &str = "-WindowsNoEditor";
/// Names with which loaders get in next to the executable. The game does not ship them.
const LOADERS: [&str; 6] = [
    "dwmapi.dll",
    "dinput8.dll",
    "version.dll",
    "winmm.dll",
    "dxgi.dll",
    "d3d11.dll",
];

const STEAM: SteamGame = PROLOGUE.steam(
    EXECUTABLE,
    &[
        r"KINGDOM HEARTS 0.2 Birth by Sleep\Binaries\Win64\KINGDOM HEARTS 0.2 Birth by Sleep.exe",
        "KINGDOM HEARTS HD 2.8 Launcher.exe",
    ],
);

impl Adapter for FragmentaryPassage {
    fn steam(&self) -> &SteamGame {
        &STEAM
    }

    fn unrecognised_files(
        &self,
        folder: &Path,
        managed: &[RelativePath],
    ) -> io::Result<Vec<PathBuf>> {
        let mut found = Vec::new();
        let mut pending = vec![PathBuf::from(PAKS)];
        while let Some(place) = pending.pop() {
            let entries = match fs::read_dir(folder.join(&place)) {
                Err(error) if is_absent(&error) => continue,
                entries => entries?,
            };
            for entry in entries {
                let entry = entry?;
                let path = place.join(entry.file_name());
                if entry.file_type()?.is_dir() {
                    // The game loads PAKs from any folder in here.
                    pending.push(path);
                } else if !(is_original(&path)
                    || relative(&path).is_some_and(|path| managed.contains(&path)))
                {
                    found.push(path);
                }
            }
        }
        for name in LOADERS {
            let path = Path::new(BINARIES).join(name);
            if fs::exists(folder.join(&path))? {
                found.push(path);
            }
        }
        found.sort();
        Ok(found)
    }

    fn unlisted_code(&self, _: &Path, _: &[RelativePath]) -> io::Result<Vec<PathBuf>> {
        Ok(Vec::new())
    }

    fn external_mods(&self, folder: &Path, unrecognised: &[PathBuf]) -> Vec<RelativePath> {
        let is_pak = |path: &&PathBuf| {
            path.starts_with(PAKS)
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("pak"))
                && fs::symlink_metadata(folder.join(path)).is_ok_and(|m| m.is_file())
        };
        let paks = unrecognised.iter().filter(is_pak);
        paks.filter_map(|path| relative(path)).collect()
    }

    fn allowed_places(&self) -> Result<Vec<RelativePath>, PathError> {
        Ok(vec![RelativePath::parse(MODS)?])
    }

    /// The library only gives this game PAKs.
    fn destination(&self, slot: &Slot<'_>) -> Result<RelativePath, PathError> {
        kh3::mod_path(MODS, slot)
    }

    fn mod_at(&self, path: &RelativePath) -> Option<ModId> {
        kh3::mod_in(MODS, path)
    }

    fn is_loader(&self, _: &RelativePath) -> bool {
        false
    }

    fn is_start_list(&self, _: &RelativePath) -> bool {
        false
    }

    fn is_settings(&self, _: &RelativePath) -> bool {
        false
    }

    fn save_folders(&self, documents: &Path) -> io::Result<Vec<(String, PathBuf)>> {
        PROLOGUE.save_folders(documents)
    }

    fn save_prefix(&self) -> &'static str {
        "KH0.2BbS"
    }

    fn other_owner(&self, path: &RelativePath) -> Option<Game> {
        collection::owner(path).filter(|game| *game != Game::FragmentaryPassage)
    }
}

/// Whether GummiHub puts the mods of this game there.
pub fn is_mod(path: &RelativePath) -> bool {
    RelativePath::parse(MODS).is_ok_and(|mods| path.is_inside(&mods))
}

/// The exact names are not known for certain, so a mod that copies them here goes unnoticed.
fn is_original(path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    path.parent() == Some(Path::new(PAKS)) && name.is_some_and(|name| name.contains(ORIGINAL_PAK))
}

fn relative(path: &Path) -> Option<RelativePath> {
    RelativePath::parse(path.to_str()?).ok()
}
