//! GummiPack: a profile as a JSON file that can be shared. It says which exact files it uses
//! and in what order, but does not contain them. Described in `docs/gummipack.md`.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::panic))]

use std::collections::{BTreeMap, BTreeSet};

use gummi_core::{Content, ModReference, Origin, Provider, Release};
use serde::{Deserialize, Serialize};

pub const EXTENSION: &str = "gummipack";
pub const MAX_BYTES: u64 = 1024 * 1024;
const SCHEMA: u32 = 1;
const MAX_MODS: usize = 1000;
const MAX_NAME_CHARS: usize = 60;
const MAX_FILE_NAME_CHARS: usize = 255;
/// The largest integer that every JSON reader keeps exact.
const MAX_SIZE: u64 = (1 << 53) - 1;

#[derive(Debug, thiserror::Error)]
pub enum PackError {
    #[error("it is not a GummiPack: {0}")]
    NotAPack(String),
    #[error("it uses schema {0}, and this version understands up to {SCHEMA}")]
    NewerSchema(u32),
    #[error("it is for another game: {0}")]
    OtherGame(String),
    #[error("{0}")]
    Invalid(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    /// Stays the same when a profile is exported again, so whoever has it can update theirs.
    pub id: String,
    pub name: String,
    pub game: String,
    /// Steam build of the game it was exported from. Only informative.
    pub steam_build: Option<String>,
    /// From highest to lowest priority.
    pub mods: Vec<ModReference>,
    /// Where each one is published, according to whoever exported it, by its SHA-256.
    pub origins: BTreeMap<[u8; 32], Origin>,
}

#[derive(Deserialize)]
struct Header {
    schema: u32,
}

#[derive(Serialize, Deserialize)]
struct Document {
    schema: u32,
    id: String,
    name: String,
    game: Game,
    mods: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Game {
    id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    steam_build: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    name: String,
    file: String,
    size: u64,
    sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    source: Option<Source>,
}

#[derive(Serialize, Deserialize)]
struct Source {
    provider: String,
    project: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    release: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    page: Option<String>,
}

impl Source {
    /// One of a kind that this version does not know is left out: it is only information.
    fn read(self) -> Option<Origin> {
        let release = self.release.zip(self.file);
        let release = release.map(|(tag, file)| Release { tag, file });
        let provider = Provider::from_name(&self.provider)?;
        let origin = Origin::new(provider, &self.project, release, self.page.as_deref())?;
        is_shareable(&origin).then_some(origin)
    }

    fn write(origin: &Origin) -> Self {
        let release = origin.release();
        let is_catalog = origin.provider() == Provider::Catalog;
        Self {
            provider: origin.provider().name().to_owned(),
            project: origin.project().to_owned(),
            release: release.map(|release| release.tag.clone()),
            file: release.map(|release| release.file.clone()),
            // The others have theirs.
            page: is_catalog.then(|| origin.page().to_string()),
        }
    }
}

/// What follows "?" in an address can be a personal key.
fn is_shareable(origin: &Origin) -> bool {
    origin.page().is_secure()
        && !origin.project().starts_with("http:")
        && !origin.project().contains('?')
        && !origin.page().as_str().contains('?')
}

impl Pack {
    /// Reads a pack for `game`. Nothing in it is trusted: it may come from anyone.
    pub fn parse(text: &str, game: &str) -> Result<Self, PackError> {
        Self::parse_any(text, &[game])
    }

    /// The same for whoever serves several games.
    pub fn parse_any(text: &str, games: &[&str]) -> Result<Self, PackError> {
        let text = text.trim_start_matches('\u{feff}');
        let not_a_pack = |error: serde_json::Error| PackError::NotAPack(error.to_string());
        let header: Header = serde_json::from_str(text).map_err(not_a_pack)?;
        match header.schema {
            SCHEMA => {}
            0 => return Err(PackError::NotAPack("schema 0 does not exist".into())),
            newer => return Err(PackError::NewerSchema(newer)),
        }
        let document: Document = serde_json::from_str(text).map_err(not_a_pack)?;
        if !games.contains(&document.game.id.as_str()) {
            return Err(PackError::OtherGame(document.game.id));
        }
        check(is_hex(&document.id, 32), "id")?;
        check(is_name(&document.name), "name")?;
        if let Some(build) = &document.game.steam_build {
            let digits = build.bytes().all(|byte| byte.is_ascii_digit());
            check(digits && (1..=20).contains(&build.len()), "game.steamBuild")?;
        }
        check(document.mods.len() <= MAX_MODS, "mods")?;

        let mut seen = BTreeSet::new();
        let mut mods = Vec::with_capacity(document.mods.len());
        let mut origins = BTreeMap::new();
        for (index, entry) in document.mods.into_iter().enumerate() {
            let field = |name: &str| format!("mods[{index}].{name}");
            check(is_name(&entry.name), &field("name"))?;
            check(is_file_name(&entry.file), &field("file"))?;
            check((1..=MAX_SIZE).contains(&entry.size), &field("size"))?;
            let sha256 = parse_sha256(&entry.sha256)
                .filter(|sha256| seen.insert(*sha256))
                .ok_or_else(|| invalid(&field("sha256")))?;
            if let Some(origin) = entry.source.and_then(Source::read) {
                origins.insert(sha256, origin);
            }
            mods.push(ModReference {
                name: entry.name,
                file_name: entry.file,
                content: Content {
                    size: entry.size,
                    sha256,
                },
            });
        }
        Ok(Self {
            id: document.id,
            name: document.name,
            game: document.game.id,
            steam_build: document.game.steam_build,
            mods,
            origins,
        })
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        let document = Document {
            schema: SCHEMA,
            id: self.id.clone(),
            name: self.name.clone(),
            game: Game {
                id: self.game.clone(),
                steam_build: self.steam_build.clone(),
            },
            mods: self
                .mods
                .iter()
                .map(|reference| Entry {
                    name: reference.name.clone(),
                    file: reference.file_name.clone(),
                    size: reference.content.size,
                    sha256: hex(&reference.content.sha256),
                    source: self
                        .origins
                        .get(&reference.content.sha256)
                        .filter(|origin| is_shareable(origin))
                        .map(Source::write),
                })
                .collect(),
        };
        Ok(serde_json::to_string_pretty(&document)? + "\n")
    }
}

fn invalid(field: &str) -> PackError {
    PackError::Invalid(format!("the value of \"{field}\" is not valid"))
}

fn check(valid: bool, field: &str) -> Result<(), PackError> {
    if valid { Ok(()) } else { Err(invalid(field)) }
}

fn is_name(name: &str) -> bool {
    let length = name.chars().count();
    name.trim() == name
        && (1..=MAX_NAME_CHARS).contains(&length)
        && !name.chars().any(char::is_control)
}

/// Only shown, never used to open anything. Even so, it must not reveal or suggest a path.
fn is_file_name(name: &str) -> bool {
    (1..=MAX_FILE_NAME_CHARS).contains(&name.chars().count())
        && !name
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c))
}

fn is_hex(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn parse_sha256(text: &str) -> Option<[u8; 32]> {
    if !is_hex(text, 64) {
        return None;
    }
    let mut sha256 = [0; 32];
    for (index, byte) in sha256.iter_mut().enumerate() {
        *byte = u8::from_str_radix(text.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    Some(sha256)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../docs/schemas/ejemplo.gummipack");

    #[test]
    fn the_published_example_is_read_and_written_the_same() {
        let pack = Pack::parse(EXAMPLE, "kh3").unwrap();
        assert_eq!(pack.mods.len(), 2);
        assert_eq!(pack.to_json().unwrap(), EXAMPLE.replace("\r\n", "\n"));
    }

    #[test]
    fn a_source_never_makes_a_pack_useless_nor_reveals_a_key() {
        let changed = |from: &str, to: &str| {
            let text = EXAMPLE.replacen(from, to, 1);
            assert_ne!(text, EXAMPLE);
            Pack::parse(&text, "kh3").unwrap().origins.len()
        };
        assert_eq!(Pack::parse(EXAMPLE, "kh3").unwrap().origins.len(), 1);
        assert_eq!(changed("\"github\"", "\"another\""), 0);
        assert_eq!(changed("autora/llave-dorada", "../x"), 0);

        let mut pack = Pack::parse(EXAMPLE, "kh3").unwrap();
        let project = "https://example.com/mods.json?key=secret#a.b";
        let page = Some("https://example.com/");
        let private = Origin::new(Provider::Catalog, project, None, page).unwrap();
        pack.origins.insert(pack.mods[1].content.sha256, private);
        assert!(!pack.to_json().unwrap().contains("secret"));
    }

    #[test]
    fn altered_or_foreign_packs_are_refused() {
        let refuse = |from: &str, to: &str| {
            assert!(EXAMPLE.contains(from), "{from}");
            Pack::parse(&EXAMPLE.replacen(from, to, 1), "kh3").unwrap_err()
        };
        assert!(matches!(
            refuse("\"schema\": 1", "\"schema\": 2"),
            PackError::NewerSchema(2)
        ));
        assert!(matches!(
            refuse("\"kh3\"", "\"kh2\""),
            PackError::OtherGame(_)
        ));
        assert!(matches!(refuse("{", "["), PackError::NotAPack(_)));
        assert!(matches!(
            refuse("\"file\"", "\"path\""),
            PackError::NotAPack(_)
        ));
        for (from, to) in [
            ("Llave_dorada_P.pak", r"C:\\Users\\someone\\a.pak"),
            ("Llave_dorada_P.pak", "../a.pak"),
            ("Llave dorada", " "),
            ("Llave dorada", r"a\nb"),
            ("\"size\": 1815", "\"size\": 0"),
            ("\"sha256\": \"", "\"sha256\": \"Z"),
            ("\"id\": \"", "\"id\": \"-"),
        ] {
            assert!(
                matches!(refuse(from, to), PackError::Invalid(_)),
                "{from} -> {to}"
            );
        }
        // The same file twice.
        let pack = Pack::parse(EXAMPLE, "kh3").unwrap();
        let mut twice = pack.clone();
        twice.mods[1].content = twice.mods[0].content;
        let text = twice.to_json().unwrap();
        assert!(matches!(
            Pack::parse(&text, "kh3"),
            Err(PackError::Invalid(_))
        ));
    }
}
