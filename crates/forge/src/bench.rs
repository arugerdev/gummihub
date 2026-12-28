//! Tries a mod away from the game, with the launcher's own library and deployment engine.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gummi_core::{Game, Problem, Role};
use gummi_deployment::{Deployment, Request};
use gummi_games::kh3;
use gummi_library::{ArrivalKind, Clashes, Imported, Library, LibraryError};
use tempfile::TempDir;

use crate::{
    CODE_FOLDER, ForgeError, PAK_FOLDER, Result, at, build, check, file_name, has_errors,
    refuse_inside,
};

/// Where the deployment engine keeps its record.
const RECORD: &str = ".gummihub";

pub struct Rehearsal {
    /// Where each file goes in the game, with its size.
    pub files: Vec<(String, u64)>,
    /// What the mod needs besides itself.
    pub problems: Vec<Problem>,
}

/// Between a mod and other packages.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Comparison {
    pub clashes: Clashes,
    /// Mods that came more than once. Only the last one of each was compared.
    pub repeated: BTreeSet<String>,
}

/// Packs a project in a temporary folder, or takes a ZIP or PAK as it is. The second value
/// keeps the folder until it is dropped.
pub fn prepare(source: &Path) -> Result<(PathBuf, Option<TempDir>)> {
    if !at(source, fs::metadata(source))?.is_dir() {
        return Ok((source.to_owned(), None));
    }
    let report = check(source)?;
    let Some(manifest) = report.manifest.as_ref().filter(|_| !report.has_errors()) else {
        return Err(has_errors(source, report));
    };
    let folder = temporary()?;
    let package = folder.path().join(file_name(manifest));
    build(source, &package, false)?;
    Ok((package, Some(folder)))
}

/// Whether a folder to compare with is made for GummiForge. If not, it is a mod that someone
/// extracted. Only for comparing: a folder of the author is always a project.
fn is_project(folder: &Path) -> Result<bool> {
    let code = folder.join(CODE_FOLDER);
    if code.join("Scripts").is_dir() || code.join("dlls").is_dir() {
        return Ok(true);
    }
    let content = folder.join(PAK_FOLDER);
    if !content.is_dir() {
        return Ok(false);
    }
    for entry in at(&content, fs::read_dir(&content))? {
        let name = at(&content, entry)?.file_name();
        if name.to_string_lossy().to_lowercase().ends_with(".pak") {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Installs a project or package in an empty folder, takes it out and makes sure that nothing is left.
/// Then, if the author chose the folder, installs it again so that they can look at it.
pub fn rehearse(source: &Path, folder: Option<&Path>) -> Result<Rehearsal> {
    let (package, _keep) = prepare(source)?;
    if let Some(folder) = folder.filter(|_| source.is_dir()) {
        refuse_inside(source, folder)?;
    }
    let bench = temporary()?;
    let (library, _) = library_with(&bench, &[(source, &package)])?;
    let game = match folder {
        Some(folder) => {
            at(folder, fs::create_dir_all(folder))?;
            if at(folder, fs::read_dir(folder))?.next().is_some() {
                return Err(ForgeError::NotEmpty);
            }
            folder.to_owned()
        }
        None => {
            let folder = bench.path().join("game");
            at(&folder, fs::create_dir(&folder))?;
            folder
        }
    };
    let profile = library.profile(
        library
            .catalog
            .active_profile()
            .map_err(LibraryError::from)?,
    )?;
    let (files, problems) = library.rehearse(&profile, kh3::destination)?;
    let allowed = kh3::allowed_places().map_err(LibraryError::from)?;
    let resolutions = BTreeMap::new();
    let mut deployment = Deployment::open(&game)?;
    let mut settle = |files: &[_]| -> Result<()> {
        let request = Request {
            files,
            allowed: &allowed,
            resolutions: &resolutions,
        };
        let plan = deployment.plan(&request)?;
        Ok(deployment.apply(&request, &plan, &|| Ok(()))?)
    };
    settle(&files)?;
    settle(&[])?;
    let mut left = Vec::new();
    for entry in at(&game, fs::read_dir(&game))? {
        let name = at(&game, entry)?.file_name();
        if name != RECORD {
            left.push(name.to_string_lossy().into_owned());
        }
    }
    if !left.is_empty() {
        return Err(ForgeError::NotRestored(left));
    }
    if folder.is_some() {
        settle(&files)?;
    }
    Ok(Rehearsal {
        files: files
            .iter()
            .map(|file| (file.path.to_string(), file.content.size))
            .collect(),
        problems,
    })
}

/// What a project or package shares with others and why they could not be used together.
pub fn conflicts(source: &Path, others: &[PathBuf]) -> Result<Comparison> {
    let (package, _keep) = prepare(source)?;
    let bench = temporary()?;
    let mut ready = Vec::new();
    for other in others {
        let is_mod = other.is_dir() && !is_project(other)?;
        ready.push(if is_mod {
            (other.clone(), None)
        } else {
            prepare(other)?
        });
    }
    let packages: Vec<_> = others
        .iter()
        .zip(&ready)
        .map(|(other, (path, _))| (other.as_path(), path.as_path()))
        .collect();
    let (mut library, mut repeated) = library_with(&bench, &packages)?;
    let active = library
        .catalog
        .active_profile()
        .map_err(LibraryError::from)?;
    let clashes = library
        .clashes(active, &package)
        .map_err(|error| refused(source, error))?;
    repeated.extend(add(&mut library, source, &package)?);
    Ok(Comparison { clashes, repeated })
}

/// Imports a package. Returns the mods in it that were already there. UE4SS is shared, so it
/// does not count.
fn add(library: &mut Library, source: &Path, package: &Path) -> Result<Vec<String>> {
    let imported = library.import(package);
    let imported = imported.map_err(|error| refused(source, error))?;
    let was_there = |item: &Imported| {
        let arrival = item.arrival;
        matches!(arrival, ArrivalKind::Known | ArrivalKind::Update)
    };
    let mods = library.catalog.mods().map_err(LibraryError::from)?;
    let is_loader = |item: &Imported| {
        let files = mods
            .iter()
            .filter(|owner| owner.id == item.mod_id)
            .flat_map(|owner| &owner.versions)
            .flat_map(|version| &version.files);
        files
            .map(|file| file.place.role)
            .any(|role| matches!(role, Role::Loader | Role::LoaderSettings))
    };
    let known = imported
        .iter()
        .filter(|item| was_there(item) && !is_loader(item));
    Ok(known.map(|item| item.name.clone()).collect())
}

fn refused(source: &Path, error: LibraryError) -> ForgeError {
    ForgeError::Package {
        path: source.to_owned(),
        error,
    }
}

/// A new library with everything in these packages turned on, each with the place it came
/// from. Nothing in it is ever run.
fn library_with(
    bench: &TempDir,
    packages: &[(&Path, &Path)],
) -> Result<(Library, BTreeSet<String>)> {
    let mut library = Library::open(&bench.path().join("library"), Game::KingdomHearts3)?;
    let mut repeated = BTreeSet::new();
    for (source, package) in packages {
        repeated.extend(add(&mut library, source, package)?);
    }
    let turn_on = |library: &mut Library| -> std::result::Result<(), LibraryError> {
        let active = library.catalog.active_profile()?;
        for owner in library.catalog.mods()? {
            for version in &owner.versions {
                library.catalog.allow(version.id)?;
            }
            library.catalog.set_enabled(active, owner.id, true)?;
        }
        Ok(())
    };
    turn_on(&mut library)?;
    Ok((library, repeated))
}

fn temporary() -> Result<TempDir> {
    let folder = tempfile::Builder::new().prefix("gummiforge-").tempdir();
    folder.map_err(|error: io::Error| ForgeError::Io {
        path: std::env::temp_dir(),
        error,
    })
}
