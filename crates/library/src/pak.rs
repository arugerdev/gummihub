//! Reads the table of contents of an Unreal PAK and writes new ones. Nothing is extracted.
//!
//! Layout, as written by Unreal 4.16 to 4.19: data, then the index, then a footer that says
//! where the index is. Kingdom Hearts III ships version 4, the newest it can read.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};

use sha1::{Digest, Sha1};

const MAGIC: u32 = 0x5A6F_12E1;
const NEWEST_VERSION: u32 = 4;
/// The folder that contains the game's project, as the game sees it.
const MOUNT_POINT: &str = "../../../";
/// One byte for the encrypted flag, which older versions leave to the data before it.
const FOOTER_BYTES: u64 = 45;
const MAX_INDEX_BYTES: u64 = 64 * 1024 * 1024;
/// Of all the paths together. The base folder is repeated in each one.
const MAX_PATH_BYTES: usize = 128 * 1024 * 1024;
const MAX_NAME_UNITS: u32 = 4096;

#[derive(Debug, thiserror::Error)]
pub enum PakError {
    #[error("it is not an Unreal PAK, or it is incomplete")]
    NotAPak,
    #[error("PAK version {0} is newer than the game can read")]
    NewerVersion(u32),
    #[error("its table of contents is encrypted")]
    Encrypted,
    #[error("its table of contents is damaged")]
    Damaged,
    #[error("it contains no files")]
    Empty,
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// Full paths of the files the PAK provides, in lower case because the game ignores case.
pub fn read_paths(file: &mut File) -> Result<BTreeSet<String>, PakError> {
    let length = file.metadata()?.len();
    let start = length.checked_sub(FOOTER_BYTES).ok_or(PakError::NotAPak)?;
    file.seek(SeekFrom::Start(start))?;
    let mut footer = [0; FOOTER_BYTES as usize];
    file.read_exact(&mut footer)?;
    let mut footer = Reader(&footer);
    let encrypted = footer.u8()? != 0;
    if footer.u32()? != MAGIC {
        return Err(PakError::NotAPak);
    }
    let version = footer.u32()?;
    let index_offset = footer.u64()?;
    let index_size = footer.u64()?;
    let index_sha1 = footer.bytes(20)?;
    match version {
        1..=NEWEST_VERSION => {}
        0 => return Err(PakError::Damaged),
        newer => return Err(PakError::NewerVersion(newer)),
    }
    if version >= 4 && encrypted {
        return Err(PakError::Encrypted);
    }
    let end = index_offset.checked_add(index_size);
    if index_size > MAX_INDEX_BYTES || end.is_none_or(|end| end > start + 1) {
        return Err(PakError::Damaged);
    }

    let mut index = vec![0; index_size as usize];
    file.seek(SeekFrom::Start(index_offset))?;
    file.read_exact(&mut index)?;
    // The game closes with an error when this does not match.
    if Sha1::digest(&index).as_slice() != index_sha1 {
        return Err(PakError::Damaged);
    }
    let mut index = Reader(&index);
    let mount_point = index.string()?;
    let count = index.u32()?;
    let mut paths = BTreeSet::new();
    let mut path_bytes = 0;
    for _ in 0..count {
        let name = index.string()?;
        index.entry(version, index_offset)?;
        let path = absolute(&mount_point, &name);
        path_bytes += path.len();
        if path_bytes > MAX_PATH_BYTES {
            return Err(PakError::Damaged);
        }
        paths.insert(path);
    }
    if paths.is_empty() {
        return Err(PakError::Empty);
    }
    Ok(paths)
}

/// `../../../` is the folder that contains the game's project.
fn absolute(mount_point: &str, name: &str) -> String {
    let joined = format!("{mount_point}/{name}").replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for part in joined.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/").to_lowercase()
}

/// A file to put in a new PAK.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// From the folder that contains the game's project, with `/`.
    pub name: String,
    pub size: u64,
    pub sha1: [u8; 20],
}

impl Entry {
    /// Its description, which goes before the data and again in the index. Without compression
    /// or encryption.
    fn describe(&self, offset: u64) -> Vec<u8> {
        let mut out = Vec::with_capacity(ENTRY_BYTES as usize);
        out.extend(offset.to_le_bytes());
        out.extend(self.size.to_le_bytes());
        out.extend(self.size.to_le_bytes());
        out.extend(0u32.to_le_bytes());
        out.extend(self.sha1);
        out.push(0);
        out.extend(0u32.to_le_bytes());
        out
    }
}

/// Size of the description of a file that is not compressed.
const ENTRY_BYTES: u64 = 53;

/// How many bytes `write` produces.
pub fn written_size(entries: &[Entry]) -> u64 {
    let data: u64 = entries.iter().map(|entry| ENTRY_BYTES + entry.size).sum();
    data + index(entries).len() as u64 + FOOTER_BYTES
}

/// Writes a version 4 PAK. The same entries always give the same bytes. `open` provides the
/// content of each one, which has to be what the entry says.
pub fn write<R: Read>(
    out: &mut dyn Write,
    entries: &[Entry],
    mut open: impl FnMut(usize) -> io::Result<R>,
) -> io::Result<()> {
    let mut index_offset = 0;
    for (place, entry) in entries.iter().enumerate() {
        // The game expects a zero here: only the index says where each file is.
        out.write_all(&entry.describe(0))?;
        let mut content = open(place)?.take(entry.size.saturating_add(1));
        let mut hasher = Sha1::new();
        let mut buffer = vec![0; 256 * 1024];
        let mut size = 0;
        loop {
            let read = content.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            hasher.update(&buffer[..read]);
            out.write_all(&buffer[..read])?;
            size += read as u64;
        }
        if size != entry.size || hasher.finalize().as_slice() != entry.sha1 {
            let detail = format!("\"{}\" changed while it was being packed", entry.name);
            return Err(io::Error::other(detail));
        }
        index_offset += ENTRY_BYTES + entry.size;
    }
    let index = index(entries);
    out.write_all(&index)?;
    out.write_all(&[0])?;
    out.write_all(&MAGIC.to_le_bytes())?;
    out.write_all(&NEWEST_VERSION.to_le_bytes())?;
    out.write_all(&index_offset.to_le_bytes())?;
    out.write_all(&(index.len() as u64).to_le_bytes())?;
    out.write_all(&Sha1::digest(&index))
}

fn index(entries: &[Entry]) -> Vec<u8> {
    let mut out = Vec::new();
    write_string(&mut out, MOUNT_POINT);
    out.extend((entries.len() as u32).to_le_bytes());
    let mut offset = 0;
    for entry in entries {
        write_string(&mut out, &entry.name);
        out.extend(entry.describe(offset));
        offset += ENTRY_BYTES + entry.size;
    }
    out
}

fn write_string(out: &mut Vec<u8>, text: &str) {
    if text.is_ascii() {
        out.extend((text.len() as i32 + 1).to_le_bytes());
        out.extend(text.as_bytes());
        out.push(0);
    } else {
        let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
        out.extend((-(units.len() as i32)).to_le_bytes());
        out.extend(units.iter().flat_map(|unit| unit.to_le_bytes()));
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, count: usize) -> Result<&'a [u8], PakError> {
        let (taken, rest) = self.0.split_at_checked(count).ok_or(PakError::Damaged)?;
        self.0 = rest;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], PakError> {
        self.bytes(N)?.try_into().map_err(|_| PakError::Damaged)
    }

    fn u8(&mut self) -> Result<u8, PakError> {
        Ok(self.array::<1>()?[0])
    }

    fn u32(&mut self) -> Result<u32, PakError> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    fn u64(&mut self) -> Result<u64, PakError> {
        Ok(u64::from_le_bytes(self.array()?))
    }

    /// The length includes the final zero. Negative means UTF-16.
    fn string(&mut self) -> Result<String, PakError> {
        let length = i32::from_le_bytes(self.array()?);
        let units = length.unsigned_abs();
        if units > MAX_NAME_UNITS {
            return Err(PakError::Damaged);
        }
        let text = if length >= 0 {
            let bytes = self.bytes(units as usize)?;
            bytes.iter().map(|byte| char::from(*byte)).collect()
        } else {
            let bytes = self.bytes(units as usize * 2)?;
            let units: Vec<u16> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .collect();
            String::from_utf16(&units).map_err(|_| PakError::Damaged)?
        };
        let text = text.strip_suffix('\0').unwrap_or(&text);
        if text.contains('\0') {
            return Err(PakError::Damaged);
        }
        Ok(text.to_owned())
    }

    /// Checks that the file's data is really there and skips the rest of its description.
    fn entry(&mut self, version: u32, data_end: u64) -> Result<(), PakError> {
        let offset = self.u64()?;
        let size = self.u64()?;
        let _uncompressed_size = self.u64()?;
        let compression = self.u32()?;
        if version == 1 {
            let _timestamp = self.u64()?;
        }
        let _sha1 = self.bytes(20)?;
        if version >= 3 {
            if compression != 0 {
                let blocks = self.u32()? as usize;
                self.bytes(blocks.checked_mul(16).ok_or(PakError::Damaged)?)?;
            }
            let _encrypted = self.u8()?;
            let _block_size = self.u32()?;
        }
        match offset.checked_add(size) {
            Some(end) if end <= data_end => Ok(()),
            _ => Err(PakError::Damaged),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_new_pak_has_the_known_bytes_and_can_be_read() {
        let contents: [&[u8]; 2] = [b"hello", b""];
        let names = ["A/a.txt", "A/b.txt"];
        let entry = |(name, content): (&str, &[u8])| Entry {
            name: name.into(),
            size: content.len() as u64,
            sha1: Sha1::digest(content).into(),
        };
        let mut entries: Vec<_> = names.into_iter().zip(contents).map(entry).collect();
        let mut out = Vec::new();
        write(&mut out, &entries, |place| Ok(contents[place])).unwrap();
        assert_eq!(out.len() as u64, written_size(&entries));
        // Calculated apart from this code, from the description of the format.
        let expected = "67fd4028f86a3d62af797d8572c20a5598cf82a0";
        let hash: String = Sha1::digest(&out)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(hash, expected);

        entries[0].name = "KINGDOM HEARTS III/Content/ñ/日本.uasset".into();
        let mut file = tempfile::tempfile().unwrap();
        write(&mut file, &entries, |place| Ok(contents[place])).unwrap();
        let paths = read_paths(&mut file).unwrap();
        let expected = ["a/b.txt", "kingdom hearts iii/content/ñ/日本.uasset"];
        assert_eq!(paths.into_iter().collect::<Vec<_>>(), expected);

        entries[0].size = 4;
        assert!(write(&mut io::sink(), &entries, |place| Ok(contents[place])).is_err());
    }
}
