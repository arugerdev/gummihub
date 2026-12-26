use std::path::PathBuf;

use crate::BuildId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    KingdomHearts3,
}

impl Game {
    /// Stable identifier used in persisted data. Never change an existing value.
    pub fn id(self) -> &'static str {
        match self {
            Self::KingdomHearts3 => "kh3-steam",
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
    /// Folder chosen by the user. `None` means automatic detection.
    pub kh3_folder: Option<PathBuf>,
    /// `None` means the default place.
    pub library_folder: Option<PathBuf>,
    /// Untested build of the game on which the user agreed to use mods.
    pub accepted_build: Option<BuildId>,
}
