use std::cmp::Ordering;
use std::fmt;
use std::path::{Path, PathBuf};

const MAX_COMPONENT_UNITS: usize = 255;

/// Location of a file inside an installation. It cannot leave the installation and is safe
/// to create on Windows. Comparison ignores case, as Windows does.
#[derive(Debug, Clone)]
pub struct RelativePath {
    text: String,
    key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PathError {
    #[error("the path is empty or has an empty component")]
    Empty,
    #[error("the path leaves the installation")]
    Escapes,
    #[error("\"{0}\" is not a valid Windows file name")]
    InvalidName(String),
}

impl RelativePath {
    pub fn parse(source: &str) -> Result<Self, PathError> {
        let names: Vec<&str> = source.split(['\\', '/']).collect();
        for name in &names {
            check_name(name)?;
        }
        let text = names.join("\\");
        Ok(Self {
            key: text.chars().map(upper_case).collect(),
            text,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn components(&self) -> impl Iterator<Item = &str> {
        self.text.split('\\')
    }

    pub fn file_name(&self) -> &str {
        self.text.rsplit('\\').next().unwrap_or(&self.text)
    }

    /// Folders that contain the file, outermost first.
    pub fn parents(&self) -> impl Iterator<Item = &str> {
        self.text
            .match_indices('\\')
            .map(|(index, _)| &self.text[..index])
    }

    pub fn is_inside(&self, folder: &Self) -> bool {
        self.key
            .strip_prefix(&folder.key)
            .is_some_and(|rest| rest.starts_with('\\'))
    }

    pub fn under(&self, root: &Path) -> PathBuf {
        root.join(&self.text)
    }
}

/// NTFS compares names in upper case, one character at a time: "ß" is not "SS" there.
fn upper_case(character: char) -> char {
    let mut upper = character.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(single), None) => single,
        _ => character,
    }
}

fn check_name(name: &str) -> Result<(), PathError> {
    match name {
        "" => return Err(PathError::Empty),
        "." | ".." => return Err(PathError::Escapes),
        _ => {}
    }
    // A colon would also allow drive letters and alternate data streams.
    let forbidden = |c: char| c < ' ' || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*');
    if name.contains(forbidden)
        || name.ends_with(['.', ' '])
        || name.encode_utf16().count() > MAX_COMPONENT_UNITS
        || is_reserved(name)
    {
        return Err(PathError::InvalidName(name.to_owned()));
    }
    Ok(())
}

/// Device names are reserved with any extension: `nul.pak` is still the null device.
fn is_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let stem = stem.to_ascii_uppercase();
    if matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return true;
    }
    stem.strip_prefix("COM")
        .or_else(|| stem.strip_prefix("LPT"))
        .is_some_and(|rest| {
            let mut chars = rest.chars();
            matches!(chars.next(), Some('0'..='9' | '¹' | '²' | '³')) && chars.next().is_none()
        })
}

impl PartialEq for RelativePath {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for RelativePath {}

impl PartialOrd for RelativePath {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RelativePath {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

impl fmt::Display for RelativePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.text.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_normal_paths_and_ignores_case() {
        let path = RelativePath::parse("Content/Paks\\~mods/ñandú 1.pak").unwrap();
        assert_eq!(path.as_str(), "Content\\Paks\\~mods\\ñandú 1.pak");
        assert_eq!(path.file_name(), "ñandú 1.pak");
        assert_eq!(
            path.parents().collect::<Vec<_>>(),
            ["Content", "Content\\Paks", "Content\\Paks\\~mods"]
        );
        assert_eq!(
            path,
            RelativePath::parse("CONTENT/paks/~MODS/ÑANDÚ 1.PAK").unwrap()
        );
        // Two different files for Windows.
        assert_ne!(
            RelativePath::parse("Straße").unwrap(),
            RelativePath::parse("Strasse").unwrap()
        );
        assert!(path.is_inside(&RelativePath::parse("content").unwrap()));
        assert!(!path.is_inside(&RelativePath::parse("con_tent").unwrap()));
    }

    #[test]
    fn rejects_dangerous_paths() {
        for path in [
            "",
            "a//b",
            "/a",
            "a/",
            "..",
            "a/../../b",
            "./a",
            "C:\\a",
            "C:a",
            "\\\\server\\share",
            "a.pak:stream",
            "nul",
            "NUL.pak",
            "a/com1.txt",
            "LPT¹",
            "aux .pak",
            "a.",
            "a ",
            "a?b",
            "a\u{0}b",
            "a\nb",
        ] {
            assert!(RelativePath::parse(path).is_err(), "{path:?} was accepted");
        }
        assert!(RelativePath::parse(&"a".repeat(256)).is_err());
        assert!(RelativePath::parse("COM.pak").is_ok());
        assert!(RelativePath::parse("console.pak").is_ok());
    }
}
