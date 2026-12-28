//! What a mod says about itself in its `mod.yml`, as OpenKH describes it.

use serde::Deserialize;

use crate::{bar, message, tables};

/// Its name in the folder of the mod.
pub const SHEET: &str = "mod.yml";

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sheet {
    pub title: Option<String>,
    pub game: Option<String>,
    pub(crate) assets: Option<Vec<Asset>>,
}

/// A file of the game that changes, or a part of one.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Asset {
    pub name: Option<String>,
    method: Option<String>,
    platform: Option<String>,
    game: Option<String>,
    /// The user of a collection chooses these one by one. They are off until then.
    collection_optional: Option<bool>,
    multi: Option<Vec<Named>>,
    source: Option<Vec<Asset>>,
    pub(crate) r#type: Option<String>,
    pub(crate) index: Option<usize>,
    pub(crate) language: Option<String>,
    pub(crate) motionset_type: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Named {
    name: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Method {
    Copy,
    /// Another file of the game, as it is.
    CopyInternal,
    Archive,
    Messages,
    Tables,
}

fn is_other(named: Option<&str>, game: &str) -> bool {
    let named = named.unwrap_or_default();
    !named.is_empty() && !named.eq_ignore_ascii_case(game)
}

impl Sheet {
    pub fn read(text: &str) -> Option<Self> {
        serde_saphyr::from_str(text.trim_start_matches('\u{feff}')).ok()
    }

    /// `game` is the code that OpenKH gives to it.
    pub fn is_for_another(&self, game: &str) -> bool {
        is_other(self.game.as_deref(), game)
    }

    /// Without what is for another game, for its version for consoles or off until chosen.
    pub fn assets(&self, game: &str) -> impl Iterator<Item = &Asset> {
        let assets = self.assets.iter().flatten();
        assets.filter(move |asset| asset.is_wanted(game))
    }

    pub fn into_assets(self, game: &str) -> impl Iterator<Item = Asset> {
        let assets = self.assets.into_iter().flatten();
        assets.filter(move |asset| asset.is_wanted(game))
    }
}

impl Asset {
    fn is_wanted(&self, game: &str) -> bool {
        !is_other(self.game.as_deref(), game)
            && self.platform.as_deref() != Some("ps2")
            && self.collection_optional != Some(true)
    }

    /// Every file of the game that gets this.
    pub fn targets(&self) -> impl Iterator<Item = &str> {
        let others = self.multi.iter().flatten().map(|other| &other.name);
        [&self.name]
            .into_iter()
            .chain(others)
            .flatten()
            .map(String::as_str)
            .filter(|name| !name.is_empty())
    }

    /// The file of the mod that takes the place of the game's, if that is all there is to do.
    pub fn whole(&self) -> Option<&str> {
        let is_whole = self.method() == Some(Method::Copy);
        self.first().filter(|_| is_whole)
    }

    /// Whether everything it asks for is known. If not, it would be left half done.
    pub fn can_be_mixed(&self) -> bool {
        let every = |check: fn(&Asset) -> bool| {
            let mut sources = self.sources().peekable();
            sources.peek().is_some() && sources.all(check)
        };
        match self.method() {
            None => false,
            Some(Method::Copy | Method::CopyInternal) => self.first().is_some(),
            Some(Method::Archive) => every(|entry| {
                let kind = entry.r#type.as_deref().and_then(bar::kind);
                let is_found = entry.name.is_some() || entry.index.is_some();
                kind.is_some() && is_found && entry.can_be_mixed()
            }),
            Some(Method::Messages) => every(|source| {
                source.name.is_some() && source.language.as_deref().is_some_and(message::knows)
            }),
            Some(Method::Tables) => every(|source| {
                let kind = source.r#type.as_deref().unwrap_or_default();
                source.name.is_some() && tables::KINDS.contains(&kind)
            }),
        }
    }

    /// The files of the mod that it needs.
    pub fn ingredients(&self) -> Vec<&str> {
        match self.method() {
            Some(Method::Copy) => self.first().into_iter().collect(),
            Some(Method::Archive) => self.sources().flat_map(Asset::ingredients).collect(),
            Some(Method::Messages | Method::Tables) => {
                self.sources().filter_map(|s| s.name.as_deref()).collect()
            }
            Some(Method::CopyInternal) | None => Vec::new(),
        }
    }

    pub(crate) fn sources(&self) -> impl Iterator<Item = &Asset> {
        self.source.iter().flatten()
    }

    pub(crate) fn first(&self) -> Option<&str> {
        self.sources()
            .next()
            .and_then(|source| source.name.as_deref())
    }

    pub(crate) fn method(&self) -> Option<Method> {
        let is_internal =
            || self.sources().next().and_then(|s| s.r#type.as_deref()) == Some("internal");
        Some(match self.method.as_deref().unwrap_or("copy") {
            "copy" if is_internal() => Method::CopyInternal,
            "copy" => Method::Copy,
            "binarc" | "bar" => Method::Archive,
            "kh2msg" => Method::Messages,
            "listpatch" => Method::Tables,
            _ => return None,
        })
    }
}
