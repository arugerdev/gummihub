//! What the user chooses to import: a PAK, a ZIP or a folder. Whoever made it is not trusted,
//! so nothing here writes to disk or follows links, and every name has to be a safe path.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use gummi_core::{PathError, RelativePath};
use zip::ZipArchive;
use zip::result::ZipError;

pub const MAX_ENTRIES: usize = 20_000;
pub const MAX_DEPTH: usize = 32;

#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("it is not a ZIP that can be read: {0}")]
    BadArchive(String),
    #[error("it is a RAR or 7z archive")]
    OtherArchive,
    #[error("it is protected with a password")]
    Encrypted,
    #[error("it uses a kind of compression that is not supported")]
    Compression,
    #[error("it has more than {MAX_ENTRIES} files or too many nested folders")]
    TooMany,
    #[error("\"{name}\" is not a safe path: {error}")]
    UnsafePath { name: String, error: PathError },
    #[error("\"{0}\" is a link")]
    Link(String),
    #[error("\"{0}\" is there twice, or is a file and a folder at once")]
    Repeated(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl From<ZipError> for SourceError {
    fn from(error: ZipError) -> Self {
        match error {
            ZipError::Io(error) => Self::Io(error),
            ZipError::UnsupportedArchive(_) | ZipError::CompressionMethodNotSupported(_) => {
                Self::Compression
            }
            error => Self::BadArchive(error.to_string()),
        }
    }
}

type Result<T> = std::result::Result<T, SourceError>;

/// The files inside, each with the size it says it has.
pub type Entries = BTreeMap<RelativePath, u64>;

pub enum Source {
    Archive {
        archive: ZipArchive<BufReader<File>>,
        indexes: BTreeMap<RelativePath, usize>,
    },
    /// The real path of each file, as it was found.
    Folder(BTreeMap<RelativePath, PathBuf>),
}

impl Source {
    pub fn open(path: &Path) -> Result<(Self, Entries)> {
        if fs::metadata(path)?.is_dir() {
            open_folder(path)
        } else {
            open_archive(path)
        }
    }

    /// Reads one of the files. The size is not enforced: the caller has to stop in time.
    pub fn read<T>(
        &mut self,
        path: &RelativePath,
        work: impl FnOnce(&mut dyn Read) -> io::Result<T>,
    ) -> Result<T> {
        let missing = || SourceError::Io(io::ErrorKind::NotFound.into());
        match self {
            Self::Archive { archive, indexes } => {
                let index = *indexes.get(path).ok_or_else(missing)?;
                Ok(work(&mut archive.by_index(index)?)?)
            }
            Self::Folder(files) => {
                let file = files.get(path).ok_or_else(missing)?;
                if fs::symlink_metadata(file)?.is_symlink() {
                    return Err(SourceError::Link(path.to_string()));
                }
                Ok(work(&mut File::open(file)?)?)
            }
        }
    }
}

fn open_archive(path: &Path) -> Result<(Source, Entries)> {
    let mut file = File::open(path)?;
    let mut start = Vec::new();
    file.by_ref().take(6).read_to_end(&mut start)?;
    if start.starts_with(b"Rar!") || start == *b"7z\xBC\xAF\x27\x1C" {
        return Err(SourceError::OtherArchive);
    }
    let mut archive = ZipArchive::new(BufReader::new(file))?;
    if archive.len() > MAX_ENTRIES {
        return Err(SourceError::TooMany);
    }
    if archive.has_duplicate_names() {
        return Err(SourceError::BadArchive("a name is repeated".into()));
    }
    let mut entries = Entries::new();
    let mut indexes = BTreeMap::new();
    for index in 0..archive.len() {
        let entry = archive.by_index_raw(index)?;
        let name = entry.name()?.into_owned();
        // Before anything looks at each of its folders.
        if name.split(['/', '\\']).count() > MAX_DEPTH {
            return Err(SourceError::TooMany);
        }
        if entry.is_symlink() {
            return Err(SourceError::Link(name));
        }
        // A folder is only as safe as its name, even if nothing is taken from it.
        let is_folder = name.ends_with(['/', '\\']);
        let path = safe_path(name.trim_end_matches(['/', '\\']))?;
        if is_folder || is_from_macos(&path) {
            continue;
        }
        if entry.encrypted() {
            return Err(SourceError::Encrypted);
        }
        indexes.insert(path.clone(), index);
        add(&mut entries, path, entry.size())?;
    }
    no_file_is_a_folder(&entries)?;
    Ok((Source::Archive { archive, indexes }, entries))
}

fn open_folder(root: &Path) -> Result<(Source, Entries)> {
    let mut entries = Entries::new();
    let mut files = BTreeMap::new();
    let mut pending = vec![(root.to_owned(), String::new(), 0)];
    while let Some((folder, prefix, depth)) = pending.pop() {
        if depth > MAX_DEPTH {
            return Err(SourceError::TooMany);
        }
        for entry in fs::read_dir(&folder)? {
            let entry = entry?;
            let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
            let path = safe_path(&name)?;
            let metadata = entry.metadata()?;
            if metadata.is_symlink() {
                return Err(SourceError::Link(name));
            }
            if metadata.is_dir() {
                pending.push((entry.path(), format!("{name}\\"), depth + 1));
            } else if !is_from_macos(&path) {
                files.insert(path.clone(), entry.path());
                add(&mut entries, path, metadata.len())?;
            }
        }
    }
    Ok((Source::Folder(files), entries))
}

/// Finder adds a small file with the name of each real one.
pub fn is_from_macos(path: &RelativePath) -> bool {
    path.components().next() == Some("__MACOSX") || path.file_name().starts_with("._")
}

fn safe_path(name: &str) -> Result<RelativePath> {
    // Some tools start every name like this.
    let clean = name.strip_prefix("./").unwrap_or(name);
    RelativePath::parse(clean).map_err(|error| SourceError::UnsafePath {
        name: name.to_owned(),
        error,
    })
}

fn add(entries: &mut Entries, path: RelativePath, size: u64) -> Result<()> {
    if entries.len() == MAX_ENTRIES {
        return Err(SourceError::TooMany);
    }
    match entries.insert(path.clone(), size) {
        None => Ok(()),
        Some(_) => Err(SourceError::Repeated(path.to_string())),
    }
}

fn no_file_is_a_folder(entries: &Entries) -> Result<()> {
    for path in entries.keys() {
        for parent in path.parents() {
            if safe_path(parent).is_ok_and(|parent| entries.contains_key(&parent)) {
                return Err(SourceError::Repeated(parent.to_owned()));
            }
        }
    }
    Ok(())
}
