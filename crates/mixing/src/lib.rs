//! Combines what mods change inside the files of the games of the collections with the original
//! files, which it reads from the packages of the game. Nothing here writes in the game. The
//! formats are the ones that OpenKH has documented: <https://openkh.dev>. See docs/mods.md.

mod bar;
mod bytes;
mod characters;
mod message;
mod originals;
mod sheet;
mod tables;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::io;

pub use originals::Originals;
pub use sheet::{Asset, SHEET, Sheet};

use bar::{Bar, Entry};
use sheet::Method;

#[derive(Debug, thiserror::Error)]
pub enum MixError {
    #[error("the file of the game is not as expected")]
    Unexpected,
    #[error("the mod does not say well what to change in \"{0}\"")]
    BadTable(String),
    #[error("this text cannot be written: {0}")]
    BadText(String),
    #[error("the mod asks for something that is not known")]
    Unknown,
    #[error("the mod lacks \"{0}\"")]
    Missing(String),
    #[error("the game does not have \"{0}\"")]
    NotInGame(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

type Result<T, E = MixError> = std::result::Result<T, E>;

/// Where the parts come from.
pub struct Pantry<'a> {
    pub originals: &'a Originals,
    /// A file of the mod, by the name that its description gives it.
    pub ingredient: &'a dyn Fn(&str) -> Result<Vec<u8>>,
}

/// What `asset` makes of a file. `base` is how it is now: the original, or what other mods have
/// already made of it.
pub fn mix(asset: &Asset, base: &[u8], pantry: &Pantry<'_>) -> Result<Vec<u8>> {
    match asset.method().ok_or(MixError::Unknown)? {
        Method::Copy => (pantry.ingredient)(asset.first().ok_or(MixError::Unknown)?),
        Method::CopyInternal => {
            let name = asset.first().ok_or(MixError::Unknown)?;
            let found = pantry.originals.find(name)?;
            found.ok_or_else(|| MixError::NotInGame(name.to_owned()))
        }
        Method::Archive => mix_archive(asset, base, pantry),
        Method::Messages => mix_messages(asset, base, pantry),
        Method::Tables => {
            let mut table = base.to_vec();
            for source in asset.sources() {
                let kind = source.r#type.as_deref().unwrap_or_default();
                table = tables::change(kind, &table, &text(source, pantry)?)?;
            }
            Ok(table)
        }
    }
}

fn text(source: &Asset, pantry: &Pantry<'_>) -> Result<String> {
    let name = source.name.as_deref().ok_or(MixError::Unknown)?;
    let bytes = (pantry.ingredient)(name)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn mix_archive(asset: &Asset, base: &[u8], pantry: &Pantry<'_>) -> Result<Vec<u8>> {
    let mut archive = if !base.is_empty() {
        Bar::read(base)?
    } else {
        let motionset = match asset.motionset_type.as_deref() {
            Some("Player") => 1,
            Some("Raw") => 2,
            _ => 0,
        };
        Bar {
            motionset,
            entries: Vec::new(),
        }
    };
    for source in asset.sources() {
        let kind = source.r#type.as_deref().and_then(bar::kind);
        let kind = kind.ok_or(MixError::Unknown)?;
        let name = source.name.as_deref().filter(|name| !name.is_empty());
        let found = match (name, source.index) {
            (Some(name), _) => {
                let name = bar::name_of(name);
                let mut entries = archive.entries.iter();
                entries.position(|entry| entry.name == name && entry.kind == kind)
            }
            (None, index) => index.filter(|index| *index < archive.entries.len()),
        };
        let at = found.unwrap_or_else(|| {
            archive.entries.push(Entry {
                kind,
                index: 0,
                name: bar::name_of(name.unwrap_or_default()),
                data: Vec::new(),
                shared: None,
            });
            archive.entries.len() - 1
        });
        let made = mix(source, &archive.entries[at].data, pantry)?;
        archive.put(at, made);
    }
    archive.write()
}

fn mix_messages(asset: &Asset, base: &[u8], pantry: &Pantry<'_>) -> Result<Vec<u8>> {
    let mut messages = match base {
        [] => message::Messages::new(),
        base => message::read(base)?,
    };
    for source in asset.sources() {
        let language = source.language.as_deref().ok_or(MixError::Unknown)?;
        let text = text(source, pantry)?;
        let wrong = || MixError::BadTable(source.name.clone().unwrap_or_default());
        let said: Option<Vec<BTreeMap<String, Option<String>>>> =
            serde_saphyr::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| wrong())?;
        for said in said.into_iter().flatten() {
            let id = said.get("id").cloned().flatten().ok_or_else(wrong)?;
            let id = match id.strip_prefix("0x") {
                Some(digits) => u16::from_str_radix(digits, 16),
                None => id.parse(),
            };
            let id = id.map_err(|_| wrong())?;
            if let Some(text) = said.get(language) {
                let text = message::encode(text.as_deref().unwrap_or_default())?;
                messages.insert(id.into(), text);
            }
        }
    }
    message::write(&messages)
}
