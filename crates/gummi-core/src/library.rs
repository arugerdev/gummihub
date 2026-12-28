//! What the user keeps outside the game and how they want to combine it.

use std::fmt;

use crate::{Content, RelativePath};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModId(pub i64);

/// One exact file of a mod. Profiles point to versions, so updating a mod in one profile
/// does not change the others.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VersionId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProfileId(pub i64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mod {
    pub id: ModId,
    pub name: String,
    /// Newest first. Never empty.
    pub versions: Vec<ModVersion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModVersion {
    pub id: VersionId,
    pub content: Content,
    /// Name of the imported file, only for display.
    pub file_name: String,
    /// Seconds since 1970.
    pub imported_at: i64,
    pub file_count: u32,
    /// False when nothing inside is in the game's own folder.
    pub for_this_game: bool,
    pub files: Vec<StoredFile>,
    /// The user accepts running its code. Always true when it has none.
    pub allowed: bool,
    /// The UE4SS library that came in the same download, if there was one.
    pub came_with: Option<[u8; 32]>,
    pub manifest: Option<ModManifest>,
}

/// What a file of a mod is for, which decides where it goes in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    Pak,
    /// Part of a mod that UE4SS runs, inside the folder of its mods.
    Script,
    /// Part of UE4SS, from the folder of the game's executable.
    Loader,
    /// Settings of UE4SS for one game, from its own folder. They replace the general ones.
    LoaderSettings,
    /// A whole file of the game, from where the game looks for it. It is not code.
    Asset,
    /// Another program that runs the scripts, for a loader that does not. From the folder of the
    /// game's executable.
    ScriptLoader,
    /// What a mod changes inside files of the game: its description, and the files it needs, from
    /// its own folder. It does not go to the game, but what comes out of it does.
    Recipe,
}

impl Role {
    pub const ALL: [Self; 7] = [
        Self::Pak,
        Self::Script,
        Self::Loader,
        Self::LoaderSettings,
        Self::Asset,
        Self::ScriptLoader,
        Self::Recipe,
    ];

    /// Whether what has this role runs, so that the user has to accept it.
    pub fn is_code(self) -> bool {
        !matches!(self, Self::Pak | Self::Asset | Self::Recipe)
    }

    /// Whether it is part of what makes mods work, and not of a mod.
    pub fn is_loader(self) -> bool {
        matches!(
            self,
            Self::Loader | Self::LoaderSettings | Self::ScriptLoader
        )
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Pak => "pak",
            Self::Script => "script",
            Self::Loader => "loader",
            Self::LoaderSettings => "loader-settings",
            Self::Asset => "asset",
            Self::ScriptLoader => "script-loader",
            Self::Recipe => "recipe",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StoredPath {
    pub role: Role,
    pub path: RelativePath,
}

impl fmt::Display for StoredPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}\\{}", self.role.name(), self.path)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredFile {
    pub place: StoredPath,
    pub content: Content,
}

/// What the author says about a version. The ranges were valid when it was imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModManifest {
    pub id: String,
    pub version: String,
    pub requires: Vec<(String, String)>,
    pub incompatible: Vec<String>,
}

impl ModVersion {
    pub fn has(&self, role: Role) -> bool {
        self.files.iter().any(|file| file.place.role == role)
    }

    /// What decides the code that the game runs with the permissions of the user.
    pub fn code(&self) -> impl Iterator<Item = &StoredFile> {
        self.files.iter().filter(|file| {
            let name = file.place.path.file_name().to_ascii_lowercase();
            // The settings of the loader can tell it to run other things.
            let runs = name.ends_with(".lua") || name.ends_with(".dll");
            file.place.role == Role::LoaderSettings || (file.place.role.is_code() && runs)
        })
    }

    /// The game only reads PAKs by itself.
    pub fn needs_loader(&self) -> bool {
        self.files.iter().any(|file| file.place.role != Role::Pak)
    }

    pub fn is_loader(&self) -> bool {
        self.files.iter().any(|file| file.place.role.is_loader())
    }

    /// Whether it depends on the exact UE4SS it was made for.
    pub fn is_native(&self) -> bool {
        self.code().any(|file| {
            let name = file.place.path.file_name().to_ascii_lowercase();
            file.place.role == Role::Script && name.ends_with(".dll")
        })
    }
}

/// How others name a game: its folder inside the PAKs, and its settings in UE4SS.
#[derive(Debug, Clone, Copy)]
pub struct GameNames {
    pub project: &'static str,
    pub loader_settings: &'static str,
}

impl GameNames {
    pub const KH3: Self = Self {
        project: "KINGDOM HEARTS III",
        loader_settings: "Kingdom Hearts 3",
    };
    /// UE4SS publishes no settings for it.
    pub const KH02: Self = Self {
        project: "KINGDOM HEARTS 0.2 Birth by Sleep",
        loader_settings: "",
    };
}

/// One file of an enabled mod, with what is needed to give it a place in the game.
#[derive(Debug, Clone, Copy)]
pub struct Slot<'a> {
    /// A higher one wins.
    pub rank: usize,
    pub mod_id: ModId,
    pub name: &'a str,
    pub file: &'a StoredFile,
    /// Tells apart the PAKs of one mod.
    pub part: usize,
}

/// Why the mods that are on cannot work together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// It needs a program to work in the game, which is off or missing.
    NeedsLoader {
        name: String,
    },
    Requires {
        name: String,
        id: String,
        range: String,
        /// The one that is on, if its version is not in the range.
        found: Option<String>,
    },
    Incompatible {
        name: String,
        other: String,
    },
    /// Each one needs another to start first.
    Cycle {
        names: Vec<String>,
    },
    /// Both have a file for the same place.
    SamePlace {
        name: String,
        other: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub id: ProfileId,
    pub name: String,
    /// From highest to lowest priority. Mods without an entry are off.
    pub entries: Vec<ProfileEntry>,
    /// Mods it should have on but whose file is not in the library, in the same order.
    pub missing: Vec<ModReference>,
    /// Identifies it in the packs exported from it.
    pub pack_id: String,
    /// What the interface shows for it. `None` if the user has not chosen anything.
    pub cover: Option<String>,
    /// The last time the game was opened with it, in seconds since 1970.
    pub played_at: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfileEntry {
    pub mod_id: ModId,
    pub version: VersionId,
    /// A mod that is turned off keeps its version and priority.
    pub enabled: bool,
}

impl Profile {
    pub fn enabled(&self) -> impl Iterator<Item = &ProfileEntry> {
        self.entries.iter().filter(|entry| entry.enabled)
    }
}

/// Two enabled mods that contain the same file. The game only uses the winner's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Overlap {
    pub winner: ModId,
    pub loser: ModId,
    pub files: Vec<String>,
}

/// One exact file of a mod, described so that it means the same in any library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModReference {
    pub name: String,
    pub file_name: String,
    pub content: Content,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestorePointId(pub i64);

/// The mods a profile had on at some moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestorePoint {
    pub id: RestorePointId,
    pub reason: RestoreReason,
    /// Seconds since 1970.
    pub saved_at: i64,
    /// From highest to lowest priority.
    pub mods: Vec<ModReference>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreReason {
    /// It was installed in the game.
    Applied,
    /// Something was about to replace it.
    Replaced,
}

/// What changes from one list of mods to another.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Comparison {
    pub only_before: Vec<String>,
    pub only_after: Vec<String>,
    /// The same mod with another file.
    pub changed: Vec<ChangedMod>,
    /// How the mods in both are ordered, if it is not the same.
    pub order: Option<Reordered>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedMod {
    pub name: String,
    pub file_before: String,
    pub file_after: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reordered {
    pub before: Vec<String>,
    pub after: Vec<String>,
}
