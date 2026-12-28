use std::path::PathBuf;

use crate::BuildId;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Game {
    #[default]
    KingdomHearts3,
    KingdomHearts1,
    ReChainOfMemories,
    KingdomHearts2,
    BirthBySleep,
    DreamDropDistance,
    /// 0.2 Birth by Sleep -A fragmentary passage-.
    FragmentaryPassage,
}

/// How the mods of a game are made and loaded, which several games share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// PAKs of Unreal Engine, and UE4SS.
    Unreal,
    /// Files that OpenKH's Panacea opens, and LuaBackend.
    OpenKh,
}

impl Game {
    pub const ALL: [Self; 7] = [
        Self::KingdomHearts3,
        Self::KingdomHearts1,
        Self::ReChainOfMemories,
        Self::KingdomHearts2,
        Self::BirthBySleep,
        Self::DreamDropDistance,
        Self::FragmentaryPassage,
    ];

    pub fn family(self) -> Family {
        match self {
            Self::KingdomHearts3 | Self::FragmentaryPassage => Family::Unreal,
            Self::KingdomHearts1
            | Self::ReChainOfMemories
            | Self::KingdomHearts2
            | Self::BirthBySleep
            | Self::DreamDropDistance => Family::OpenKh,
        }
    }

    /// Stable identifier used in persisted data. Never change an existing value.
    pub fn id(self) -> &'static str {
        match self {
            Self::KingdomHearts3 => "kh3-steam",
            Self::KingdomHearts1 => "kh1-steam",
            Self::ReChainOfMemories => "recom-steam",
            Self::KingdomHearts2 => "kh2-steam",
            Self::BirthBySleep => "bbs-steam",
            Self::DreamDropDistance => "kh3d-steam",
            Self::FragmentaryPassage => "kh02-steam",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|game| game.id() == id)
    }

    /// How it is called in what people share, whatever the shop. Never change an existing value.
    pub fn code(self) -> &'static str {
        match self {
            Self::KingdomHearts3 => "kh3",
            Self::KingdomHearts1 => "kh1",
            Self::ReChainOfMemories => "recom",
            Self::KingdomHearts2 => "kh2",
            Self::BirthBySleep => "bbs",
            Self::DreamDropDistance => "kh3d",
            Self::FragmentaryPassage => "kh02",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|game| game.code() == code)
    }

    /// Its own folder for something that each game keeps apart, such as its library. The first
    /// game has the names from when it was the only one.
    pub fn folder(self, name: &str) -> String {
        match self {
            Self::KingdomHearts3 => name.to_owned(),
            _ => format!("{name}-{}", self.code()),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Spanish,
    English,
}

impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::Spanish => "es",
            Self::English => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        [Self::Spanish, Self::English]
            .into_iter()
            .find(|language| language.code() == code)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    pub language: Language,
    /// The one that is being used. The rest is only about it.
    pub game: Game,
    /// Folder chosen by the user. `None` means automatic detection.
    pub game_folder: Option<PathBuf>,
    /// `None` means the default place.
    pub library_folder: Option<PathBuf>,
    /// Untested build of the game on which the user agreed to use mods.
    pub accepted_build: Option<BuildId>,
}
