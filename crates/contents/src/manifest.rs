//! What the author of a mod can say about it in `gummihub.json`. Described in
//! `docs/manifiesto.md`.

use std::collections::{BTreeMap, BTreeSet};

use gummi_core::RelativePath;
use semver::{Version, VersionReq};
use serde_json::{Map, Value};

pub const MAX_BYTES: u64 = 64 * 1024;
pub const SCHEMA: u64 = 1;
const MAX_NAME_CHARS: usize = 60;
const MAX_RELATIONS: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    #[error("gummihub.json uses schema {0}, and this version understands up to {SCHEMA}")]
    NewerSchema(u64),
    #[error("gummihub.json is not valid: {0}")]
    Invalid(String),
    #[error("\"{field}\" in gummihub.json is not valid: {detail}", field = field.name())]
    Field {
        field: ManifestField,
        detail: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestField {
    Schema,
    Id,
    Name,
    Version,
    Requires,
    Incompatible,
}

impl ManifestField {
    pub fn name(self) -> &'static str {
        match self {
            Self::Schema => "schema",
            Self::Id => "id",
            Self::Name => "name",
            Self::Version => "version",
            Self::Requires => "requires",
            Self::Incompatible => "incompatible",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: Version,
    pub requires: BTreeMap<String, VersionReq>,
    pub incompatible: BTreeSet<String>,
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Self, ManifestError> {
        Self::check(text).map_err(|mut errors| errors.swap_remove(0))
    }

    /// Like `parse`, but with everything that is wrong. There is always at least one error.
    pub fn check(text: &str) -> Result<Self, Vec<ManifestError>> {
        let text = text.trim_start_matches('\u{feff}');
        let document: Map<String, Value> = serde_json::from_str(text)
            .map_err(|error| vec![ManifestError::Invalid(error.to_string())])?;
        match document.get("schema").map(Value::as_u64) {
            Some(Some(SCHEMA)) => {}
            Some(Some(newer)) if newer > SCHEMA => {
                return Err(vec![ManifestError::NewerSchema(newer)]);
            }
            _ => return Err(vec![wrong(ManifestField::Schema, "it has to be 1")]),
        }
        let mut errors = Vec::new();
        let id = keep(&mut errors, ManifestField::Id, read_id(&document));
        let name = keep(&mut errors, ManifestField::Name, read_name(&document));
        let version = keep(&mut errors, ManifestField::Version, read_version(&document));
        let requires = keep(
            &mut errors,
            ManifestField::Requires,
            read_requires(&document),
        );
        let incompatible = read_incompatible(&document);
        let incompatible = keep(&mut errors, ManifestField::Incompatible, incompatible);
        if let (Some(id), Some(requires), Some(incompatible)) = (&id, &requires, &incompatible) {
            if requires.contains_key(id) {
                errors.push(wrong(ManifestField::Requires, "the mod is in its own list"));
            }
            if incompatible.contains(id) {
                errors.push(wrong(
                    ManifestField::Incompatible,
                    "the mod is in its own list",
                ));
            }
            if let Some(both) = incompatible.iter().find(|id| requires.contains_key(*id)) {
                let detail = format!("\"{both}\" is also in \"requires\"");
                errors.push(wrong(ManifestField::Incompatible, detail));
            }
            if requires.len() + incompatible.len() > MAX_RELATIONS {
                let detail = format!("there are more than {MAX_RELATIONS} relations");
                errors.push(wrong(ManifestField::Requires, detail));
            }
        }
        match (id, name, version, requires, incompatible) {
            (Some(id), Some(name), Some(version), Some(requires), Some(incompatible))
                if errors.is_empty() =>
            {
                Ok(Self {
                    id,
                    name,
                    version,
                    requires,
                    incompatible,
                })
            }
            _ => Err(errors),
        }
    }
}

fn wrong(field: ManifestField, detail: impl ToString) -> ManifestError {
    ManifestError::Field {
        field,
        detail: detail.to_string(),
    }
}

fn keep<T>(
    errors: &mut Vec<ManifestError>,
    field: ManifestField,
    result: Result<T, String>,
) -> Option<T> {
    result
        .map_err(|detail| errors.push(wrong(field, detail)))
        .ok()
}

fn text<'a>(document: &'a Map<String, Value>, key: &str) -> Result<&'a str, String> {
    let value = document.get(key).ok_or("it is missing")?;
    Ok(value.as_str().ok_or("it has to be a text")?)
}

fn read_id(document: &Map<String, Value>) -> Result<String, String> {
    let id = text(document, "id")?;
    if is_id(id) {
        Ok(id.to_owned())
    } else {
        Err(format!("\"{id}\""))
    }
}

fn read_name(document: &Map<String, Value>) -> Result<String, String> {
    let name = text(document, "name")?.trim();
    if name.is_empty() {
        return Err("it is empty".into());
    }
    if name.chars().count() > MAX_NAME_CHARS || name.chars().any(char::is_control) {
        return Err(format!(
            "it has more than {MAX_NAME_CHARS} characters or strange ones"
        ));
    }
    Ok(name.to_owned())
}

fn read_version(document: &Map<String, Value>) -> Result<Version, String> {
    let version = text(document, "version")?;
    Version::parse(version).map_err(|error| format!("\"{version}\": {error}"))
}

fn read_requires(document: &Map<String, Value>) -> Result<BTreeMap<String, VersionReq>, String> {
    let Some(value) = document.get("requires") else {
        return Ok(BTreeMap::new());
    };
    let list = value.as_object().ok_or("it has to be an object")?;
    let mut found = BTreeMap::new();
    for (id, range) in list {
        if !is_id(id) {
            return Err(format!("\"{id}\" is not a valid id"));
        }
        let range = range.as_str().ok_or("each range has to be a text")?;
        let parsed = VersionReq::parse(range);
        let parsed = parsed.map_err(|error| format!("\"{range}\": {error}"))?;
        found.insert(id.clone(), parsed);
    }
    Ok(found)
}

fn read_incompatible(document: &Map<String, Value>) -> Result<BTreeSet<String>, String> {
    let Some(value) = document.get("incompatible") else {
        return Ok(BTreeSet::new());
    };
    let list = value.as_array().ok_or("it has to be a list")?;
    let mut found = BTreeSet::new();
    for id in list {
        let id = id.as_str().ok_or("each id has to be a text")?;
        if !is_id(id) {
            return Err(format!("\"{id}\" is not a valid id"));
        }
        found.insert(id.to_owned());
    }
    Ok(found)
}

/// It also names files and folders, so it has to be a name that Windows accepts.
fn is_id(id: &str) -> bool {
    (3..=64).contains(&id.len())
        && RelativePath::parse(id).is_ok()
        && !id.starts_with(['.', '-'])
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-'))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../docs/schemas/ejemplo-gummihub.json");

    #[test]
    fn the_published_example_is_valid_and_contradictions_are_not() {
        let manifest = Manifest::parse(EXAMPLE).unwrap();
        assert_eq!(manifest.id, "autora.espada-dorada");
        assert_eq!(manifest.requires.len(), 1);
        for (from, to) in [
            ("\"schema\": 1", "\"schema\": 0"),
            ("autora.espada-dorada", "Espada Dorada"),
            ("autora.espada-dorada", "autora.base"),
            ("autora.espada-dorada", "aux.espada"),
            ("autora.espada-dorada", "autora."),
            ("^2.0", "two"),
            ("1.2.0", "1.2"),
        ] {
            let text = EXAMPLE.replace(from, to);
            assert_ne!(text, EXAMPLE);
            let error = Manifest::parse(&text);
            assert!(matches!(error, Err(ManifestError::Field { .. })), "{to}");
        }
        // The author sees everything that is wrong at once.
        let text = EXAMPLE.replace("1.2.0", "1").replace("^2.0", "two");
        assert_eq!(Manifest::check(&text).unwrap_err().len(), 2);
        let newer = Manifest::parse(&EXAMPLE.replace("\"schema\": 1", "\"schema\": 2"));
        assert_eq!(newer, Err(ManifestError::NewerSchema(2)));
    }
}
