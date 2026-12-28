//! What there is inside a file with mods. Reads it without trusting it and runs nothing. The
//! launcher and the community server share it, so both see the same.

mod inspection;
mod manifest;
mod openkh;
mod package;
pub mod pak;
mod source;

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use gummi_core::{Content, Family, Game, GameNames, Role, StoredFile};
pub use inspection::{Inspection, Limits, Report, Sign, inspect};
pub use manifest::{
    MAX_BYTES as MAX_MANIFEST_BYTES, Manifest, ManifestError, ManifestField,
    SCHEMA as MANIFEST_SCHEMA,
};
pub use package::{
    MANIFEST, Package, PackageError, classify, folder_name, has_extension, pak_name,
};
pub use pak::PakError;
use sha2::{Digest, Sha256};
pub use source::{Entries, MAX_DEPTH, MAX_ENTRIES, Source, SourceError, is_from_macos};

/// Blueprint mods only work through a loader that finds this file by the name of the PAK.
const LOADER_ENTRY: &str = "/modactor.uasset";

#[derive(Debug, thiserror::Error)]
pub enum InsideError {
    #[error(transparent)]
    Pak(#[from] PakError),
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error(transparent)]
    Package(#[from] PackageError),
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    #[error("it is a Blueprint mod")]
    Blueprint,
    #[error("it has programs or other archives inside: {0:?}")]
    Programs(Vec<String>),
    #[error("it takes too much once it is unpacked")]
    TooLarge,
    #[error("{path}: {error}", path = path.display())]
    Io { path: PathBuf, error: io::Error },
}

type Result<T, E = InsideError> = std::result::Result<T, E>;

/// The mods inside, as each game organises them. `stem` names what has no name of its own.
pub fn packages(
    source: &mut Source,
    entries: &Entries,
    stem: &str,
    game: Game,
    manifest: Option<Manifest>,
) -> Result<Vec<Package>> {
    match game.family() {
        Family::Unreal => {
            let found = classify(entries, stem, names(game).loader_settings, manifest)?;
            // Nobody has published a UE4SS that works in this one.
            let runs_code = game != Game::FragmentaryPassage;
            let code = |package: &Package| package.files.iter().any(|(f, _)| f.role != Role::Pak);
            if !runs_code && found.iter().any(code) {
                return Err(PackageError::Code.into());
            }
            Ok(found)
        }
        Family::OpenKh => openkh::packages(source, entries, stem, game, manifest),
    }
}

fn names(game: Game) -> GameNames {
    match game {
        Game::FragmentaryPassage => GameNames::KH02,
        _ => GameNames::KH3,
    }
}

/// Whether a mod that changes these files changes something of the game. Code does not say it.
pub fn is_for(game: Game, paths: &[String]) -> bool {
    match game.family() {
        Family::Unreal => {
            let folder = format!("{}/", names(game).project.to_lowercase());
            paths.is_empty() || paths.iter().any(|path| path.starts_with(&folder))
        }
        // Another one would not have been recognised.
        Family::OpenKh => true,
    }
}

/// The files inside a PAK that GummiHub would accept.
pub fn read_mod(path: &Path) -> Result<Vec<String>> {
    let mut file = at(path, File::open(path))?;
    let paths = pak::read_paths(&mut file)?;
    if paths.iter().any(|path| path.ends_with(LOADER_ENTRY)) {
        return Err(InsideError::Blueprint);
    }
    Ok(paths.into_iter().collect())
}

/// At the top, or in the only folder there is.
pub fn read_manifest(source: &mut Source, entries: &Entries) -> Result<Option<Manifest>> {
    let mut tops: BTreeSet<_> = BTreeSet::new();
    tops.extend(entries.keys().filter_map(|path| path.components().next()));
    let found = entries.iter().find(|(path, _)| {
        let depth = path.components().count();
        path.file_name().eq_ignore_ascii_case(MANIFEST)
            && (depth == 1 || (depth == 2 && tops.len() == 1))
    });
    let Some((path, size)) = found else {
        return Ok(None);
    };
    if *size > MAX_MANIFEST_BYTES {
        return Err(ManifestError::Invalid("it is too large".into()).into());
    }
    let text = source.read(path, |file| {
        let mut text = String::new();
        file.take(MAX_MANIFEST_BYTES).read_to_string(&mut text)?;
        Ok(text)
    })?;
    Ok(Some(Manifest::parse(&text)?))
}

/// What identifies a mod with these files, in the order of their places. The same PAK is the
/// same mod, wherever it comes from.
pub fn content_of(files: &[StoredFile], manifest: Option<&Manifest>) -> Content {
    match files {
        [file] if file.place.role == Role::Pak && manifest.is_none() => file.content,
        files => identity(files, manifest),
    }
}

/// The hash of the list of its files: the same ones give the same result however they were
/// compressed. Described in `docs/gummipack.md`.
fn identity(files: &[StoredFile], manifest: Option<&Manifest>) -> Content {
    let mut list = String::from("gummihub-mod-1\n");
    if let Some(manifest) = manifest {
        let mut line = |key: &str, id: &str, value: &str| {
            list.push_str(&format!("{key} {id} {value}\n"));
        };
        line("id", &manifest.id, &manifest.version.to_string());
        for (id, range) in &manifest.requires {
            line("requires", id, &range.to_string());
        }
        for id in &manifest.incompatible {
            line("incompatible", id, "*");
        }
    }
    let mut size = 0u64;
    for file in files {
        size = size.saturating_add(file.content.size);
        let hash = hex(&file.content.sha256);
        let place = file.place.to_string().replace('\\', "/");
        list.push_str(&format!("{hash} {} {place}\n", file.content.size));
    }
    Content {
        size,
        sha256: Sha256::digest(&list).into(),
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn at<T>(path: &Path, result: io::Result<T>) -> Result<T> {
    result.map_err(|error| InsideError::Io {
        path: path.to_owned(),
        error,
    })
}
