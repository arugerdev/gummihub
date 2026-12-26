use std::fs::{self, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use gummi_core::{Content, Observed, RelativePath};
use gummi_storage::{copy_new, read_content};

use crate::{DeployError, Result};

/// Adds the affected path to an error.
pub fn at<T>(path: &Path, result: io::Result<T>) -> Result<T> {
    result.map_err(|error| DeployError::Io {
        path: path.to_owned(),
        error,
    })
}

/// Does not follow links, so a broken link also counts as something that exists.
pub fn exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if is_absent(&error) => Ok(false),
        Err(error) => at(path, Err(error)),
    }
}

fn is_absent(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

pub fn require_real_folder(path: &Path) -> Result<()> {
    // `is_dir` is false for links and junctions here.
    if at(path, fs::symlink_metadata(path))?.is_dir() {
        Ok(())
    } else {
        Err(DeployError::UnsafeFolder)
    }
}

pub fn fingerprint(path: &Path) -> Result<Content> {
    at(path, gummi_storage::fingerprint(path))
}

pub fn holds(path: &Path, content: Content) -> Result<bool> {
    at(path, gummi_storage::holds(path, content))
}

/// Walks down from the installation so that no link along the way is followed.
pub fn observe(root: &Path, path: &RelativePath) -> Result<Observed> {
    for parent in path.parents() {
        let parent = root.join(parent);
        match fs::symlink_metadata(&parent) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Ok(Observed::Obstructed),
            Err(error) if is_absent(&error) => return Ok(Observed::Absent),
            Err(error) => return at(&parent, Err(error)),
        }
    }
    let target = path.under(root);
    match fs::symlink_metadata(&target) {
        Ok(metadata) if metadata.is_file() => fingerprint(&target).map(Observed::File),
        Ok(_) => Ok(Observed::Obstructed),
        Err(error) if is_absent(&error) => Ok(Observed::Absent),
        Err(error) => at(&target, Err(error)),
    }
}

pub fn copy_checked(from: &Path, to: &Path, expected: Content) -> Result<()> {
    // Never write more than planned, even if the source grew.
    let limit = expected.size.saturating_add(1);
    if at(from, copy_new(from, to, limit))? != expected {
        return Err(DeployError::WrongContent(from.to_owned()));
    }
    Ok(())
}

/// Moves within the volume. Windows would silently replace an existing target.
pub fn move_new(from: &Path, to: &Path) -> Result<()> {
    if exists(to)? {
        return Err(DeployError::Interfered(PathBuf::from(to)));
    }
    at(from, fs::rename(from, to))
}

/// Moves a file only if it still has the expected content. Nobody can write to it or replace
/// it while it is being read.
pub fn move_if_unchanged(from: &Path, to: &Path, expected: Content) -> Result<bool> {
    const SHARE_READ: u32 = 1;
    let opened = OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .open(from);
    let mut file = at(from, opened)?;
    if at(from, read_content(&mut file))? != expected {
        return Ok(false);
    }
    drop(file);
    move_new(from, to)?;
    Ok(true)
}

/// Removes a folder if it is empty. Returns false while it has to be kept.
/// Windows would also remove a link to a full folder, so links are left alone and forgotten.
pub fn remove_empty_folder(root: &Path, folder: &RelativePath) -> Result<bool> {
    for step in folder.parents().chain([folder.as_str()]) {
        let path = root.join(step);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => return Ok(true),
            Err(error) if is_absent(&error) => return Ok(true),
            Err(error) => return at(&path, Err(error)),
        }
    }
    Ok(fs::remove_dir(folder.under(root)).is_ok())
}

/// Best effort: a read-only file cannot be opened for this, and that is not a failure.
pub fn flush(path: &Path) {
    if let Ok(file) = OpenOptions::new().write(true).open(path) {
        let _ = file.sync_all();
    }
}
