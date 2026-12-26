use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;

use gummi_core::Content;
use sha2::{Digest, Sha256};

const BUFFER_BYTES: usize = 1024 * 1024;

pub fn fingerprint(path: &Path) -> io::Result<Content> {
    read_content(&mut File::open(path)?)
}

pub fn read_content(from: &mut impl Read) -> io::Result<Content> {
    transfer(from, &mut io::sink())
}

/// Whether `path` is a normal file with exactly this content.
pub fn holds(path: &Path, content: Content) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && metadata.len() == content.size => {
            Ok(fingerprint(path)? == content)
        }
        Ok(_) => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

/// Copies at most `limit` bytes to a file that must not exist and makes sure they reach the
/// disk. Returns what was written.
pub fn copy_new(from: &Path, to: &Path, limit: u64) -> io::Result<Content> {
    write_new(&mut File::open(from)?, to, limit)
}

/// The same, from anything that can be read.
pub fn write_new(from: &mut dyn Read, to: &Path, limit: u64) -> io::Result<Content> {
    let mut target = File::create_new(to)?;
    let copied = transfer(&mut from.take(limit), &mut target)?;
    target.sync_all()?;
    Ok(copied)
}

fn transfer(from: &mut impl Read, to: &mut impl Write) -> io::Result<Content> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; BUFFER_BYTES];
    let mut size = 0;
    loop {
        let read = match from.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        hasher.update(&buffer[..read]);
        to.write_all(&buffer[..read])?;
        size += read as u64;
    }
    Ok(Content {
        size,
        sha256: hasher.finalize().into(),
    })
}
