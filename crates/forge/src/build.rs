//! Packs a project. The same files always give the same bytes: sorted names, a fixed date and
//! nothing about the computer or the moment.

use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use gummi_library::{Manifest, pak};
use sha1::{Digest, Sha1};
use tempfile::NamedTempFile;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, System, ZipWriter};

use crate::check::{Origin, Report, check};
use crate::project::{Files, ProjectFile};
use crate::{ForgeError, Result, at, has_errors, refuse_inside};

const COMPRESSION: i64 = 6;
/// From here on the ZIP needs longer fields. Compressing can make a file slightly larger.
const LARGE: u64 = 0xF000_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Built {
    pub path: PathBuf,
    pub size: u64,
    /// Of the package, so that others can check that theirs is the same.
    pub sha256: [u8; 32],
}

/// `autora.espada-dorada-1.2.0.zip`
pub fn file_name(manifest: &Manifest) -> String {
    format!("{}-{}.zip", manifest.id, manifest.version)
}

/// Checks the project and writes its package. Nothing is left behind if it fails.
pub fn build(project: &Path, output: &Path, replace: bool) -> Result<Built> {
    let report = check(project)?;
    if report.has_errors() {
        return Err(has_errors(project, report));
    }
    let folder = match output.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    refuse_inside(project, folder)?;
    if !replace && at(output, fs::exists(output))? {
        return Err(ForgeError::Exists);
    }
    let partial = at(folder, NamedTempFile::new_in(folder))?;
    let packed = write_package(&report, partial.as_file());
    at(output, packed)?;
    let persisted = if replace {
        partial.persist(output).map_err(|error| error.error)
    } else {
        partial
            .persist_noclobber(output)
            .map_err(|error| error.error)
    };
    at(output, persisted.and_then(|file| file.sync_all()))?;
    let content = at(output, gummi_storage::fingerprint(output))?;
    Ok(Built {
        path: output.to_owned(),
        size: content.size,
        sha256: content.sha256,
    })
}

fn write_package(report: &Report, file: &File) -> io::Result<()> {
    let mut archive = ZipWriter::new(BufWriter::with_capacity(1024 * 1024, file));
    for (name, origin) in &report.contents {
        match origin {
            Origin::File(file) => {
                archive.start_file(name.as_str(), options(file.size))?;
                let mut source = File::open(&file.source)?.take(file.size.saturating_add(1));
                if io::copy(&mut source, &mut archive)? != file.size {
                    return Err(changed(&file.source));
                }
            }
            Origin::Pak(files) => {
                let (entries, sources) = describe(files)?;
                archive.start_file(name.as_str(), options(pak::written_size(&entries)))?;
                pak::write(&mut archive, &entries, |place| File::open(sources[place]))?;
            }
        }
    }
    archive.finish()?.flush()
}

fn options(size: u64) -> SimpleFileOptions {
    SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .compression_level(Some(COMPRESSION))
        .last_modified_time(DateTime::DEFAULT)
        .unix_permissions(0o644)
        .system(System::Unix)
        .large_file(size >= LARGE)
}

fn describe(files: &Files) -> io::Result<(Vec<pak::Entry>, Vec<&Path>)> {
    let mut found = Vec::with_capacity(files.len());
    for (path, file) in files {
        let entry = pak::Entry {
            name: path.to_string().replace('\\', "/"),
            size: file.size,
            sha1: hash(file)?,
        };
        found.push((entry, file.source.as_path()));
    }
    found.sort_by(|(a, _), (b, _)| a.name.cmp(&b.name));
    Ok(found.into_iter().unzip())
}

fn hash(file: &ProjectFile) -> io::Result<[u8; 20]> {
    let mut source = File::open(&file.source)?.take(file.size.saturating_add(1));
    let mut hasher = Sha1::new();
    let mut buffer = vec![0; 1024 * 1024];
    let mut size = 0;
    loop {
        let read = source.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        size += read as u64;
    }
    if size == file.size {
        Ok(hasher.finalize().into())
    } else {
        Err(changed(&file.source))
    }
}

fn changed(path: &Path) -> io::Error {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    io::Error::other(format!("\"{name}\" changed while it was being packed"))
}
