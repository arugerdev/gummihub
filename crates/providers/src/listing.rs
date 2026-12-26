//! What a source offers, the same for all of them.

use gummi_core::{Origin, Provider, Release as Published, WebAddress};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// It is kept to be able to look for mods without connecting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listing {
    pub name: String,
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// What identifies it in its provider, as in `Origin`.
    pub project: String,
    pub name: String,
    pub author: String,
    pub summary: String,
    pub category: Option<String>,
    pub page: String,
    /// Newest first. Empty if it can only be downloaded from its page.
    pub releases: Vec<Release>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    pub tag: String,
    /// How its author calls it, if the tag is only for its source.
    #[serde(default)]
    pub label: Option<String>,
    /// "2026-12-25".
    pub date: Option<String>,
    /// Its author does not consider it finished.
    pub preview: bool,
    /// Steam builds of the game in which its author says it works.
    pub tested_on: Vec<String>,
    pub files: Vec<File>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct File {
    pub name: String,
    #[serde(serialize_with = "write_address", deserialize_with = "read_address")]
    pub address: WebAddress,
    pub size: u64,
    #[serde(serialize_with = "write_hash", deserialize_with = "read_hash")]
    pub sha256: Option<[u8; 32]>,
    /// How many times it has been downloaded, if the source counts it.
    #[serde(default)]
    pub downloads: Option<u64>,
}

impl Entry {
    /// `None` if its source does not count them.
    pub fn downloads(&self) -> Option<u64> {
        let files = self.releases.iter().flat_map(|release| &release.files);
        files.filter_map(|file| file.downloads).reduce(|a, b| a + b)
    }

    /// Where one of its files comes from. `None` if the source gave something not valid.
    pub fn origin(&self, provider: Provider, release: &Release, file: &File) -> Option<Origin> {
        let release = Published {
            tag: release.tag.clone(),
            file: file.name.clone(),
        };
        Origin::new(provider, &self.project, Some(release), Some(&self.page))
    }

    /// The finished releases that are later than all that are here, newest first. `known` are
    /// the releases of this same project in the library.
    pub fn newer(&self, known: &[&str]) -> impl Iterator<Item = &Release> {
        let have = |release: &Release| known.contains(&release.tag.as_str());
        let candidates = self.releases.iter().take_while(move |r| !have(r));
        candidates.filter(|release| !release.preview && !release.files.is_empty())
    }
}

impl Release {
    /// The file that takes the place of another from an earlier release: the only one that is
    /// called the same except for its version. A project can publish several mods.
    pub fn successor(&self, of: &str) -> Option<&File> {
        let wanted = without_version(of);
        let mut same = self
            .files
            .iter()
            .filter(|file| without_version(&file.name) == wanted);
        same.next().filter(|_| same.next().is_none())
    }
}

/// "UE4SS_v4.0.0.zip" and "ue4ss-4.1.zip" are the same without numbers nor separators.
fn without_version(name: &str) -> String {
    let name = name.to_lowercase();
    let mut kept = String::new();
    let mut rest = name.char_indices().peekable();
    while let Some((at, letter)) = rest.next() {
        let after = name.get(at + letter.len_utf8()..).unwrap_or("");
        let starts_word = !kept.ends_with(|c: char| c.is_alphabetic());
        let is_mark =
            letter == 'v' && starts_word && after.starts_with(|c: char| c.is_ascii_digit());
        if letter.is_ascii_digit() {
            // Also what separates one number from the next.
            while rest
                .next_if(|(_, c)| c.is_ascii_digit() || "._-".contains(*c))
                .is_some()
            {}
            kept.push('#');
        } else if !is_mark {
            kept.push(letter);
        }
    }
    // A name can also have no number at all in the first release.
    kept.retain(|letter| !"#._- ".contains(letter));
    kept
}

/// The only kinds that GummiHub opens.
pub fn is_usable(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.ends_with(".zip") || name.ends_with(".pak")
}

pub fn parse_hash(text: &str) -> Option<[u8; 32]> {
    if text.len() != 64 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let mut hash = [0; 32];
    for (index, byte) in hash.iter_mut().enumerate() {
        *byte = u8::from_str_radix(text.get(index * 2..index * 2 + 2)?, 16).ok()?;
    }
    Some(hash)
}

fn write_address<S: Serializer>(address: &WebAddress, to: S) -> Result<S::Ok, S::Error> {
    to.serialize_str(address.as_str())
}

fn read_address<'de, D: Deserializer<'de>>(from: D) -> Result<WebAddress, D::Error> {
    let text = String::deserialize(from)?;
    WebAddress::parse(&text).ok_or_else(|| de::Error::custom("the address is not valid"))
}

fn write_hash<S: Serializer>(hash: &Option<[u8; 32]>, to: S) -> Result<S::Ok, S::Error> {
    let text = hash.map(|hash| {
        hash.iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    });
    text.serialize(to)
}

fn read_hash<'de, D: Deserializer<'de>>(from: D) -> Result<Option<[u8; 32]>, D::Error> {
    let text = Option::<String>::deserialize(from)?;
    text.map(|text| parse_hash(&text).ok_or_else(|| de::Error::custom("the hash is not valid")))
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, preview: bool, files: &[&str]) -> Release {
        let file = |name: &&str| File {
            name: (*name).to_owned(),
            address: WebAddress::parse("https://example.com/a.zip").unwrap(),
            size: 1,
            sha256: None,
            downloads: None,
        };
        Release {
            tag: tag.into(),
            label: None,
            date: None,
            preview,
            tested_on: Vec::new(),
            files: files.iter().map(file).collect(),
        }
    }

    #[test]
    fn only_a_later_and_finished_release_is_an_update() {
        let mut entry = Entry {
            project: "a/b".into(),
            name: "b".into(),
            author: "a".into(),
            summary: String::new(),
            category: None,
            page: "https://example.com/".into(),
            releases: vec![
                release("4.1-test", true, &["a.zip"]),
                release("4.0", false, &["a.zip"]),
                release("3.0", false, &["a.zip"]),
            ],
        };
        let newer =
            |entry: &Entry, known: &[&str]| entry.newer(known).next().map(|r| r.tag.clone());
        assert_eq!(newer(&entry, &["3.0"]), Some("4.0".into()));
        // The one in use may be older than all that the source still lists.
        assert_eq!(newer(&entry, &["1.0"]), Some("4.0".into()));
        assert_eq!(newer(&entry, &["3.0", "4.0"]), None);
        assert_eq!(newer(&entry, &["4.1-test"]), None);
        entry.releases[1].files.clear();
        assert_eq!(newer(&entry, &["3.0"]), None);
    }

    #[test]
    fn a_file_is_followed_from_one_release_to_the_next_only_without_doubt() {
        let new = release(
            "4.1",
            false,
            &["UE4SS_v4.1.0.zip", "zDEV-UE4SS_v4.1.0.zip", "zMapGenBP.zip"],
        );
        let next = |of: &str| new.successor(of).map(|file| file.name.as_str());
        assert_eq!(next("UE4SS_v4.0.0.zip"), Some("UE4SS_v4.1.0.zip"));
        assert_eq!(next("zMapGenBP.zip"), Some("zMapGenBP.zip"));
        assert_eq!(next("Other.zip"), None);
        let sizes = release("2", false, &["Mod_2k.zip", "Mod_4k.zip"]);
        assert_eq!(sizes.successor("Mod_2k.zip"), None);
        let another = release("coat-1.0", false, &["Coat.zip"]);
        assert!(another.successor("Keyblade.zip").is_none());
        let first = release("2", false, &["my-mod 2.0.zip"]);
        assert!(first.successor("My_Mod.zip").is_some());
    }
}
