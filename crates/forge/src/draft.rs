//! What the author fills in about a mod, and how it gets to `gummihub.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use gummi_library::{MANIFEST, MANIFEST_SCHEMA, MAX_MANIFEST_BYTES, Manifest, ManifestError};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use tempfile::NamedTempFile;

use crate::{ForgeError, Result, at};

/// It may not be valid yet: `save` says what is wrong.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    pub id: String,
    pub name: String,
    pub version: String,
    pub requires: BTreeMap<String, String>,
    pub incompatible: BTreeSet<String>,
}

/// In the order in which people read it.
#[derive(Serialize)]
struct Document<'a> {
    schema: u64,
    id: &'a str,
    name: &'a str,
    version: &'a str,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    requires: &'a BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    incompatible: &'a BTreeSet<String>,
    #[serde(flatten)]
    others: BTreeMap<String, Value>,
}

const TOO_LARGE: &str = "it is too large";

const KNOWN: [&str; 6] = [
    "schema",
    "id",
    "name",
    "version",
    "requires",
    "incompatible",
];

impl Draft {
    /// What `gummihub.json` says, even if something in it is wrong. Empty if there is none.
    pub fn read(project: &Path) -> Result<Self> {
        let document = read_document(project)?;
        let text = |key: &str| {
            let value = document.get(key).and_then(Value::as_str);
            value.unwrap_or_default().to_owned()
        };
        let requires = document.get("requires").and_then(Value::as_object);
        let incompatible = document.get("incompatible").and_then(Value::as_array);
        Ok(Self {
            id: text("id"),
            name: text("name"),
            version: text("version"),
            requires: requires
                .into_iter()
                .flatten()
                .map(|(id, range)| (id.clone(), range.as_str().unwrap_or_default().to_owned()))
                .collect(),
            incompatible: incompatible
                .into_iter()
                .flatten()
                .filter_map(|id| id.as_str().map(str::to_owned))
                .collect(),
        })
    }

    /// Writes `gummihub.json`, unless something is wrong. Keeps what it does not know.
    pub fn save(&self, project: &Path) -> Result<()> {
        let document = read_document(project)?;
        refuse_loss(&document)?;
        let mut others: BTreeMap<_, _> = document.into_iter().collect();
        others.retain(|key, _| !KNOWN.contains(&key.as_str()));
        let text = self.to_json(others)?;
        let path = project.join(MANIFEST);
        // The previous one stays until the new one is complete.
        let mut file = at(&path, NamedTempFile::new_in(project))?;
        at(&path, file.write_all(text.as_bytes()))?;
        at(&path, file.persist(&path).map_err(|error| error.error))?;
        Ok(())
    }

    /// Fails with everything that is wrong.
    pub fn validate(&self) -> Result<()> {
        self.to_json(BTreeMap::new()).map(drop)
    }

    pub(crate) fn to_json(&self, others: BTreeMap<String, Value>) -> Result<String> {
        let document = Document {
            schema: MANIFEST_SCHEMA,
            id: self.id.trim(),
            name: self.name.trim(),
            version: self.version.trim(),
            requires: &self.requires,
            incompatible: &self.incompatible,
            others,
        };
        let text = serde_json::to_string_pretty(&document)
            .map_err(|error| ForgeError::BadManifest(error.to_string()))?;
        Manifest::check(&text).map_err(ForgeError::BadDraft)?;
        let text = text + "\n";
        if text.len() as u64 > MAX_MANIFEST_BYTES {
            return Err(ForgeError::BadManifest(TOO_LARGE.into()));
        }
        Ok(text)
    }
}

/// `read` leaves out what it does not understand, so saving would delete it.
fn refuse_loss(document: &Map<String, Value>) -> Result<()> {
    let schema = document.get("schema").and_then(Value::as_u64);
    if let Some(newer) = schema.filter(|schema| *schema > MANIFEST_SCHEMA) {
        return Err(ForgeError::BadDraft(vec![ManifestError::NewerSchema(
            newer,
        )]));
    }
    let requires = document.get("requires").is_none_or(Value::is_object);
    let incompatible = document.get("incompatible").is_none_or(|list| {
        let list = list.as_array();
        list.is_some_and(|list| list.iter().all(Value::is_string))
    });
    let wrong = match (requires, incompatible) {
        (true, true) => return Ok(()),
        (false, _) => "\"requires\" has to be an object",
        (_, false) => "\"incompatible\" has to be a list of texts",
    };
    Err(ForgeError::BadManifest(wrong.into()))
}

fn read_document(project: &Path) -> Result<Map<String, Value>> {
    // Without a folder there is no project, which is not the same as having no description.
    at(project, fs::read_dir(project))?;
    let path = project.join(MANIFEST);
    let size = match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Map::new()),
        metadata => at(&path, metadata)?.len(),
    };
    if size > MAX_MANIFEST_BYTES {
        return Err(ForgeError::BadManifest(TOO_LARGE.into()));
    }
    let text = at(&path, fs::read_to_string(&path))?;
    serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|error| ForgeError::BadManifest(error.to_string()))
}

/// `Espada dorada` becomes `espada-dorada`.
pub fn suggest_id(name: &str) -> String {
    let mut id = String::new();
    for character in name.to_lowercase().chars() {
        let plain = match character {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        };
        if plain.is_ascii_alphanumeric() {
            id.push(plain);
        } else if !id.is_empty() && !id.ends_with('-') {
            id.push('-');
        }
        if id.len() == 50 {
            break;
        }
    }
    id.trim_end_matches('-').to_owned()
}
