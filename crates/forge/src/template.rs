//! Original starting points for a mod. None of them has anything from the game.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use gummi_core::Language;
use gummi_games::kh3;
use gummi_library::{MANIFEST, folder_name};

use crate::{CODE_FOLDER, Draft, ForgeError, PAK_FOLDER, Result, at};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    /// Replaces files of the game.
    Content,
    Lua,
    /// A C++ library, compiled with other tools.
    Native,
}

impl Template {
    pub const ALL: [Self; 3] = [Self::Content, Self::Lua, Self::Native];

    pub fn name(self) -> &'static str {
        match self {
            Self::Content => "content",
            Self::Lua => "lua",
            Self::Native => "cpp",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|known| known.name() == name)
    }

    fn guide(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Content, Language::Spanish) => include_str!("../templates/es/content.txt"),
            (Self::Content, Language::English) => include_str!("../templates/en/content.txt"),
            (Self::Lua, Language::Spanish) => include_str!("../templates/es/lua.txt"),
            (Self::Lua, Language::English) => include_str!("../templates/en/lua.txt"),
            (Self::Native, Language::Spanish) => include_str!("../templates/es/native.txt"),
            (Self::Native, Language::English) => include_str!("../templates/en/native.txt"),
        }
    }
}

/// Creates a project in a folder that is empty or does not exist yet.
pub fn create(folder: &Path, template: Template, draft: &Draft, language: Language) -> Result<()> {
    let manifest = draft.to_json(BTreeMap::new())?;
    at(folder, fs::create_dir_all(folder))?;
    if at(folder, fs::read_dir(folder))?.next().is_some() {
        return Err(ForgeError::NotEmpty);
    }
    let write = |path: &Path, text: &str| {
        let text = text
            .replace("\r\n", "\n")
            .replace("{id}", draft.id.trim())
            .replace("{name}", draft.name.trim());
        at(path, fs::write(path, text))
    };
    let (guide, script, sample) = match language {
        Language::Spanish => (
            "LEEME.txt",
            include_str!("../templates/es/main.lua"),
            include_str!("../templates/es/sample.txt"),
        ),
        Language::English => (
            "README.txt",
            include_str!("../templates/en/main.lua"),
            include_str!("../templates/en/sample.txt"),
        ),
    };
    match template {
        Template::Content => {
            let content = folder.join(PAK_FOLDER).join(kh3::NAMES.project);
            let own = content.join("Content").join(folder_name(draft.id.trim()));
            at(&own, fs::create_dir_all(&own))?;
            write(&own.join(guide), sample)?;
        }
        Template::Lua => {
            let scripts = folder.join(CODE_FOLDER).join("Scripts");
            at(&scripts, fs::create_dir_all(&scripts))?;
            write(&scripts.join("main.lua"), script)?;
        }
        Template::Native => {
            let libraries = folder.join(CODE_FOLDER).join("dlls");
            at(&libraries, fs::create_dir_all(&libraries))?;
        }
    }
    write(&folder.join(guide), template.guide(language))?;
    let path = folder.join(MANIFEST);
    at(&path, fs::write(&path, manifest))
}
