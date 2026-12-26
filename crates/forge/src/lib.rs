//! GummiForge: creates, checks and packs mods. The command line and the interface both use
//! this, so the same project gives the same result. See docs/gummiforge.md.

mod bench;
mod build;
mod check;
mod draft;
mod project;
mod template;
mod texts;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub use bench::{Comparison, Rehearsal, conflicts, prepare, rehearse};
pub use build::{Built, build, file_name};
pub use check::{Diagnostic, Finding, Item, Report, Severity, check};
pub use draft::{Draft, suggest_id};
use gummi_deployment::DeployError;
use gummi_library::{LibraryError, ManifestError};
pub use template::{Template, create};
pub use texts::explain_manifest;

/// What goes inside the PAK, from the folder that contains the game's project.
pub const PAK_FOLDER: &str = "pak";
/// What UE4SS runs: the content of the mod's folder.
pub const CODE_FOLDER: &str = "code";

#[derive(Debug, thiserror::Error)]
pub enum ForgeError {
    #[error("the folder already has other files")]
    NotEmpty,
    #[error("the project in {path} has errors", path = project.display())]
    HasErrors {
        project: PathBuf,
        diagnostics: Vec<Diagnostic>,
    },
    #[error("the description is not valid")]
    BadDraft(Vec<ManifestError>),
    #[error("gummihub.json cannot be edited: {0}")]
    BadManifest(String),
    #[error("it would be inside the project")]
    InsideProject,
    #[error("the file already exists")]
    Exists,
    #[error("the test folder is not as it was after removing the mod")]
    NotRestored(Vec<String>),
    #[error("{path}: {error}", path = path.display())]
    Package { path: PathBuf, error: LibraryError },
    #[error(transparent)]
    Library(#[from] LibraryError),
    #[error(transparent)]
    Deploy(#[from] DeployError),
    #[error("{path}: {error}", path = path.display())]
    Io { path: PathBuf, error: io::Error },
}

type Result<T> = std::result::Result<T, ForgeError>;

fn at<T>(path: &Path, result: io::Result<T>) -> Result<T> {
    result.map_err(|error| ForgeError::Io {
        path: path.to_owned(),
        error,
    })
}

pub fn has_errors(project: &Path, report: Report) -> ForgeError {
    ForgeError::HasErrors {
        project: project.to_owned(),
        diagnostics: report.diagnostics,
    }
}

/// Nothing but the description is written inside a project. It may have several paths, such as
/// the ones of a shared folder, so the folders themselves are compared.
fn refuse_inside(project: &Path, place: &Path) -> Result<()> {
    let place = at(place, std::path::absolute(place))?;
    let existing = place.ancestors().find(|folder| folder.exists());
    let existing = existing.unwrap_or(&place);
    let existing = at(existing, fs::canonicalize(existing))?;
    let is_project = |folder: &Path| same_file::is_same_file(folder, project).unwrap_or(false);
    if existing.ancestors().any(is_project) {
        return Err(ForgeError::InsideProject);
    }
    Ok(())
}
