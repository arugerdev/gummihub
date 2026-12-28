//! The games that Steam sells inside "KINGDOM HEARTS -HD 1.5+2.5 ReMIX-" and "KINGDOM HEARTS HD 2.8
//! Final Chapter Prologue". Those of a collection share a folder, so only one of them has its mods
//! in place at a time. OpenKH's Panacea reads the files of the mods
//! from a folder in place of the game's, and LuaBackend runs their scripts.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gummi_core::{Game, ModId, PathError, RelativePath, Role, Slot};

use crate::installation::{SteamGame, is_absent};
use crate::{Adapter, accounts_in, kh02};

pub struct Collection {
    app_id: u32,
    folder: &'static str,
    /// With any of them open, the files of the folder are in use.
    executables: &'static [&'static str],
    /// Its folder in the documents, where all its games keep what is saved.
    documents: &'static str,
}

pub struct Collected {
    game: Game,
    steam: SteamGame,
    collection: &'static Collection,
    /// Makes Panacea go on from the menu of the collection to the game.
    straight: &'static str,
    /// How the names of its saved games begin.
    save_prefix: &'static str,
}

const LAUNCHER: &str = "KINGDOM HEARTS HD 1.5+2.5 Launcher.exe";
const KH1: &str = "KINGDOM HEARTS FINAL MIX.exe";
const RECOM: &str = "KINGDOM HEARTS Re_Chain of Memories.exe";
const KH2: &str = "KINGDOM HEARTS II FINAL MIX.exe";
const BBS: &str = "KINGDOM HEARTS Birth by Sleep FINAL MIX.exe";

const LAUNCHER_28: &str = "KINGDOM HEARTS HD 2.8 Launcher.exe";
const DDD: &str = "KINGDOM HEARTS Dream Drop Distance.exe";

const REMIX: Collection = Collection {
    app_id: 2_552_430,
    folder: "KINGDOM HEARTS -HD 1.5+2.5 ReMIX-",
    executables: &[KH1, RECOM, KH2, BBS, "KINGDOM HEARTS Theater.exe"],
    documents: "KINGDOM HEARTS HD 1.5+2.5 ReMIX",
};

pub const PROLOGUE: Collection = Collection {
    app_id: 2_552_440,
    folder: "KINGDOM HEARTS HD 2.8 Final Chapter Prologue",
    executables: &[DDD, kh02::EXECUTABLE],
    documents: "KINGDOM HEARTS HD 2.8 Final Chapter Prologue",
};

impl Collection {
    pub const fn steam(
        &self,
        executable: &'static str,
        required_files: &'static [&'static str],
    ) -> SteamGame {
        SteamGame {
            app_id: self.app_id,
            folder: self.folder,
            executable,
            in_menu: true,
            neighbours: self.executables,
            required_files,
            verified_builds: &[],
        }
    }

    pub fn save_folders(&self, documents: &Path) -> io::Result<Vec<(String, PathBuf)>> {
        let own = documents.join("My Games").join(self.documents);
        accounts_in(&own.join("Steam"))
    }
}

pub const KINGDOM_HEARTS_1: Collected = Collected {
    game: Game::KingdomHearts1,
    steam: REMIX.steam(KH1, &[KH1, LAUNCHER, r"Image\dt\kh1_first.pkg"]),
    collection: &REMIX,
    straight: "quick_launch=kh1",
    // Theater has its own, which begins with `KHFM_Theater`.
    save_prefix: "KHFM_WW",
};

pub const RE_CHAIN_OF_MEMORIES: Collected = Collected {
    game: Game::ReChainOfMemories,
    steam: REMIX.steam(RECOM, &[RECOM, LAUNCHER, r"Image\dt\Recom.pkg"]),
    collection: &REMIX,
    straight: "quick_launch=Recom",
    save_prefix: "KHReCoM",
};

pub const KINGDOM_HEARTS_2: Collected = Collected {
    game: Game::KingdomHearts2,
    steam: REMIX.steam(KH2, &[KH2, LAUNCHER, r"Image\dt\kh2_first.pkg"]),
    collection: &REMIX,
    straight: "quick_launch=kh2",
    save_prefix: "KHII",
};

pub const BIRTH_BY_SLEEP: Collected = Collected {
    game: Game::BirthBySleep,
    steam: REMIX.steam(BBS, &[BBS, LAUNCHER, r"Image\dt\bbs_first.pkg"]),
    collection: &REMIX,
    straight: "quick_launch=bbs",
    save_prefix: "KHBbSFM",
};

pub const DREAM_DROP_DISTANCE: Collected = Collected {
    game: Game::DreamDropDistance,
    steam: PROLOGUE.steam(DDD, &[DDD, LAUNCHER_28]),
    collection: &PROLOGUE,
    straight: "quick_launch=kh3d",
    save_prefix: "KH3D",
};

/// What the game reads, in packages whose names begin with the code of each game.
const PACKAGES: &str = r"Image\dt";
/// GummiHub's own folder in the game. Panacea looks inside for one with the code of the game.
const MODS: &str = "GummiHub";
const SCRIPTS: &str = "scripts";
/// Windows looks for this library next to the executable first, and Panacea starts from it.
const LOADER_ENTRY: &str = "DBGHELP.dll";
/// Panacea starts it if it is there.
const SCRIPT_LOADER: &str = "LuaBackend.dll";
const DEPENDENCIES: &str = "dependencies";
const LOADER_SETTINGS: &str = "panacea_settings.txt";
const SCRIPT_LOADER_SETTINGS: &str = "LuaBackend.toml";
/// The only library that the collection ships next to its executables.
const ORIGINAL_LIBRARY: &str = "steam_api64.dll";

impl Adapter for Collected {
    fn steam(&self) -> &SteamGame {
        &self.steam
    }

    /// Libraries next to the executables, which is how every loader gets in.
    fn unrecognised_files(
        &self,
        folder: &Path,
        managed: &[RelativePath],
    ) -> io::Result<Vec<PathBuf>> {
        let mut found = Vec::new();
        for entry in fs::read_dir(folder)? {
            let name = PathBuf::from(entry?.file_name());
            let runs = name
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("dll") || e.eq_ignore_ascii_case("asi"));
            let original = name.as_os_str().eq_ignore_ascii_case(ORIGINAL_LIBRARY);
            if runs && !original && !is_in(managed, &name) {
                found.push(name);
            }
        }
        found.sort();
        Ok(found)
    }

    /// Panacea uses whatever there is in the folder, also what is not code.
    fn unlisted_code(&self, folder: &Path, managed: &[RelativePath]) -> io::Result<Vec<PathBuf>> {
        let mut found = Vec::new();
        let script_loader = PathBuf::from(SCRIPT_LOADER);
        if fs::exists(folder.join(&script_loader))? && !is_in(managed, &script_loader) {
            found.push(script_loader);
        }
        let mut pending = vec![PathBuf::from(MODS)];
        while let Some(place) = pending.pop() {
            let entries = match fs::read_dir(folder.join(&place)) {
                Err(error) if is_absent(&error) => continue,
                entries => entries?,
            };
            for entry in entries {
                let entry = entry?;
                let path = place.join(entry.file_name());
                if entry.file_type()?.is_dir() {
                    pending.push(path);
                } else if !is_in(managed, &path) {
                    found.push(path);
                }
            }
        }
        found.sort();
        Ok(found)
    }

    fn external_mods(&self, _: &Path, _: &[PathBuf]) -> Vec<RelativePath> {
        Vec::new()
    }

    fn allowed_places(&self) -> Result<Vec<RelativePath>, PathError> {
        [
            MODS,
            LOADER_ENTRY,
            SCRIPT_LOADER,
            DEPENDENCIES,
            LOADER_SETTINGS,
            SCRIPT_LOADER_SETTINGS,
        ]
        .into_iter()
        .map(RelativePath::parse)
        .collect()
    }

    fn destination(&self, slot: &Slot<'_>) -> Result<RelativePath, PathError> {
        let path = &slot.file.place.path;
        let code = self.game.code();
        match slot.file.place.role {
            Role::Asset => RelativePath::parse(&format!(r"{MODS}\{code}\{path}")),
            Role::Script => RelativePath::parse(&format!(r"{MODS}\{code}\{SCRIPTS}\{path}")),
            // The library never gives these games one of the other three.
            Role::Loader | Role::ScriptLoader | Role::LoaderSettings | Role::Pak | Role::Recipe => {
                Ok(path.clone())
            }
        }
    }

    fn originals(&self, folder: &Path) -> Vec<PathBuf> {
        let prefix = self.game.code().to_lowercase();
        let is_own = |path: &PathBuf| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let name = name.to_lowercase();
            name.starts_with(&prefix) && name.ends_with(".hed")
        };
        let found = fs::read_dir(folder.join(PACKAGES)).into_iter().flatten();
        let mut found: Vec<_> = found.flatten().map(|entry| entry.path()).collect();
        found.retain(is_own);
        found.sort();
        found
    }

    fn mod_at(&self, _: &RelativePath) -> Option<ModId> {
        None
    }

    fn is_loader(&self, path: &RelativePath) -> bool {
        is(path, LOADER_ENTRY)
    }

    fn is_start_list(&self, path: &RelativePath) -> bool {
        is(path, LOADER_SETTINGS) || is(path, SCRIPT_LOADER_SETTINGS)
    }

    /// With other settings Panacea would not find the mods, so changing them is not respected in
    /// silence.
    fn is_settings(&self, _: &RelativePath) -> bool {
        false
    }

    /// Steam opens the menu of the collection. With this line, Panacea goes on to the game, and
    /// then takes the line away.
    fn straight_to_game(&self) -> Option<(&'static str, &'static str)> {
        Some((LOADER_SETTINGS, self.straight))
    }

    fn save_folders(&self, documents: &Path) -> io::Result<Vec<(String, PathBuf)>> {
        self.collection.save_folders(documents)
    }

    /// The other games of the collection keep theirs in the same folder.
    fn save_prefix(&self) -> &'static str {
        self.save_prefix
    }

    fn other_owner(&self, path: &RelativePath) -> Option<Game> {
        owner(path).filter(|game| *game != self.game)
    }
}

/// The game of a collection whose mods have that place.
pub fn owner(path: &RelativePath) -> Option<Game> {
    if kh02::is_mod(path) {
        return Some(Game::FragmentaryPassage);
    }
    let mut parts = path.components();
    if !parts.next()?.eq_ignore_ascii_case(MODS) {
        return None;
    }
    Game::from_code(&parts.next()?.to_lowercase())
}

fn is(path: &RelativePath, name: &str) -> bool {
    RelativePath::parse(name).is_ok_and(|known| *path == known)
}

fn is_in(managed: &[RelativePath], path: &Path) -> bool {
    let path = path
        .to_str()
        .and_then(|path| RelativePath::parse(path).ok());
    path.is_some_and(|path| managed.contains(&path))
}
