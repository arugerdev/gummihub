//! Commands for people who make mods. The project that is open is known here and not in the
//! interface, which never sends a path.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use gummi_core::Language;
use gummi_forge::{
    Draft, ForgeError, Severity, Template, build, check, create, explain_manifest, file_name,
    prepare, rehearse,
};
use gummi_games::kh3;
use gummi_library::{ManifestError, ManifestField, folder_name};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;

use crate::SettingsFile;
use crate::appearance::show_folder;
use crate::mods::{
    Failure, ImportReport, Outcome, ProblemView, import, in_background, open_library,
};

const MAX_LISTED: usize = 20;

#[derive(Default)]
pub struct OpenProject(Mutex<Option<PathBuf>>);

impl OpenProject {
    fn get(&self) -> Outcome<PathBuf> {
        let folder = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        folder
            .clone()
            .ok_or_else(|| Failure::new("outdated", "no project is open"))
    }

    fn set(&self, folder: PathBuf) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(folder);
    }
}

impl From<ForgeError> for Failure {
    fn from(error: ForgeError) -> Self {
        let detail = error.to_string();
        let (reason, subject) = match error {
            ForgeError::Library(error) | ForgeError::Package { error, .. } => return error.into(),
            ForgeError::NotEmpty => ("folderNotEmpty", None),
            ForgeError::HasErrors { .. } | ForgeError::BadDraft(_) => ("projectHasErrors", None),
            ForgeError::BadManifest(_) => ("manifestUnreadable", None),
            ForgeError::InsideProject => ("insideProject", None),
            ForgeError::NotRestored(left) => ("notRestored", Some(left.join(", "))),
            ForgeError::Exists | ForgeError::Deploy(_) | ForgeError::Io { .. } => {
                ("projectUnreadable", None)
            }
        };
        Self {
            reason,
            subject,
            detail,
        }
    }
}

/// The description, as the form has it.
#[derive(Serialize, Deserialize)]
pub struct Description {
    id: String,
    name: String,
    version: String,
    requires: Vec<Requirement>,
    incompatible: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Requirement {
    id: String,
    range: String,
}

impl From<Draft> for Description {
    fn from(draft: Draft) -> Self {
        Self {
            id: draft.id,
            name: draft.name,
            version: draft.version,
            requires: draft
                .requires
                .into_iter()
                .map(|(id, range)| Requirement { id, range })
                .collect(),
            incompatible: draft.incompatible.into_iter().collect(),
        }
    }
}

impl TryFrom<Description> for Draft {
    type Error = ForgeError;

    /// Fails if the same mod is needed twice: only one of the two ranges would remain.
    fn try_from(form: Description) -> Result<Self, ForgeError> {
        let mut requires = BTreeMap::new();
        for item in form.requires {
            let id = item.id.trim().to_owned();
            if requires.contains_key(&id) {
                let detail = format!("\"{id}\" is there twice");
                return Err(ForgeError::BadDraft(vec![ManifestError::Field {
                    field: ManifestField::Requires,
                    detail,
                }]));
            }
            requires.insert(id, item.range.trim().to_owned());
        }
        let incompatible = form.incompatible.iter().map(|id| id.trim().to_owned());
        Ok(Self {
            id: form.id,
            name: form.name,
            version: form.version,
            requires,
            incompatible: incompatible.collect(),
        })
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    folder: String,
    description: Description,
    /// Whether the package can be created.
    ready: bool,
    diagnostics: Vec<DiagnosticView>,
    contents: Vec<ItemView>,
    content_count: usize,
}

#[derive(Serialize)]
struct DiagnosticView {
    severity: &'static str,
    message: String,
    solution: &'static str,
    paths: Vec<String>,
    count: usize,
}

#[derive(Serialize)]
struct ItemView {
    path: String,
    size: u64,
    /// How many files the PAK that is created has.
    packed: Option<usize>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Described {
    Done { project: ProjectView },
    Invalid { problems: Vec<Explained> },
}

#[derive(Serialize)]
pub struct Explained {
    message: String,
    solution: &'static str,
}

#[derive(Serialize)]
pub struct ClashesView {
    overlaps: Vec<SharedView>,
    problems: Vec<ProblemView>,
}

#[derive(Serialize)]
struct SharedView {
    other: String,
    count: usize,
    files: Vec<String>,
}

#[derive(Serialize)]
pub struct RehearsalView {
    /// Where each file goes in the game.
    files: Vec<Placed>,
    /// What the mod needs besides itself.
    problems: Vec<ProblemView>,
}

#[derive(Serialize)]
struct Placed {
    path: String,
    size: u64,
}

#[derive(Serialize)]
pub struct BuiltView {
    file: String,
    size: u64,
    sha256: String,
}

fn language(code: &str) -> Language {
    Language::from_code(code).unwrap_or_default()
}

fn look(folder: &Path, language: Language) -> Outcome<ProjectView> {
    let report = check(folder)?;
    // If it cannot be read, a diagnostic says why.
    let draft = Draft::read(folder).unwrap_or_default();
    let ready = !report.has_errors();
    let items = report.items();
    Ok(ProjectView {
        folder: folder.display().to_string(),
        description: draft.into(),
        ready,
        content_count: items.len(),
        contents: items
            .into_iter()
            .take(MAX_LISTED)
            .map(|item| ItemView {
                path: item.path,
                size: item.size,
                packed: item.packed,
            })
            .collect(),
        diagnostics: report
            .diagnostics
            .into_iter()
            .map(|known| {
                let (message, solution) = known.finding.explain(language);
                DiagnosticView {
                    severity: match known.finding.severity() {
                        Severity::Error => "error",
                        Severity::Warning => "warning",
                        Severity::Note => "note",
                    },
                    message,
                    solution,
                    count: known.paths.len(),
                    paths: known.paths.into_iter().take(MAX_LISTED).collect(),
                }
            })
            .collect(),
    })
}

fn invalid(errors: &[ManifestError], language: Language) -> Described {
    let explained = errors.iter().map(|error| {
        let (message, solution) = explain_manifest(error, language);
        Explained { message, solution }
    });
    Described::Invalid {
        problems: explained.collect(),
    }
}

/// The project that is open, checked again. `None` if there is none yet.
#[tauri::command]
pub async fn load_project(
    project: State<'_, OpenProject>,
    code: String,
) -> Outcome<Option<ProjectView>> {
    let Ok(folder) = project.get() else {
        return Ok(None);
    };
    in_background(move || Ok(Some(look(&folder, language(&code))?))).await
}

#[tauri::command]
pub async fn open_project(
    app: AppHandle,
    window: WebviewWindow,
    project: State<'_, OpenProject>,
    code: String,
    title: String,
) -> Outcome<Option<ProjectView>> {
    let Some(folder) = pick_folder(app, window, title).await? else {
        return Ok(None);
    };
    let chosen = folder.clone();
    let view = in_background(move || look(&folder, language(&code))).await?;
    project.set(chosen);
    Ok(Some(view))
}

/// Creates a project in a new folder inside the one the user chooses. The description is
/// checked before asking.
#[tauri::command]
pub async fn create_project(
    app: AppHandle,
    window: WebviewWindow,
    project: State<'_, OpenProject>,
    code: String,
    title: String,
    template: String,
    description: Description,
) -> Outcome<Option<Described>> {
    let language = language(&code);
    let template = Template::from_name(&template)
        .ok_or_else(|| Failure::new("other", "there is no such template"))?;
    let checked = Draft::try_from(description).and_then(|draft| {
        draft.validate()?;
        Ok(draft)
    });
    let draft = match checked {
        Err(ForgeError::BadDraft(errors)) => return Ok(Some(invalid(&errors, language))),
        checked => checked?,
    };
    let Some(parent) = pick_folder(app, window, title).await? else {
        return Ok(None);
    };
    let folder = parent.join(folder_name(draft.id.trim()));
    let created = folder.clone();
    let view = in_background(move || {
        create(&folder, template, &draft, language)?;
        look(&folder, language)
    })
    .await?;
    project.set(created);
    Ok(Some(Described::Done { project: view }))
}

#[tauri::command]
pub async fn describe_project(
    project: State<'_, OpenProject>,
    code: String,
    description: Description,
) -> Outcome<Described> {
    let folder = project.get()?;
    in_background(move || {
        let language = language(&code);
        let saved = Draft::try_from(description).and_then(|draft| draft.save(&folder));
        match saved {
            Err(ForgeError::BadDraft(errors)) => Ok(invalid(&errors, language)),
            saved => {
                saved?;
                let project = look(&folder, language)?;
                Ok(Described::Done { project })
            }
        }
    })
    .await
}

/// Compares the project with the mods that are on in the active profile.
#[tauri::command]
pub async fn project_conflicts(
    file: State<'_, SettingsFile>,
    project: State<'_, OpenProject>,
) -> Outcome<ClashesView> {
    let (settings, folder) = (file.0.clone(), project.get()?);
    in_background(move || {
        let (package, _keep) = prepare(&folder)?;
        let library = open_library(&settings)?;
        let active = library.catalog.active_profile()?;
        let clashes = library.clashes(active, &package, kh3::NAMES)?;
        let mods = library.catalog.mods()?;
        Ok(ClashesView {
            overlaps: clashes
                .overlaps
                .into_iter()
                .map(|(other, files)| SharedView {
                    other,
                    count: files.len(),
                    files: files.into_iter().take(MAX_LISTED).collect(),
                })
                .collect(),
            problems: clashes
                .problems
                .into_iter()
                .map(|problem| ProblemView::new(problem, &mods))
                .collect(),
        })
    })
    .await
}

/// Installs it in a temporary folder and takes it out.
#[tauri::command]
pub async fn rehearse_project(project: State<'_, OpenProject>) -> Outcome<RehearsalView> {
    let folder = project.get()?;
    in_background(move || {
        let done = rehearse(&folder, None)?;
        let files = done.files.into_iter();
        let problems = done.problems.into_iter();
        Ok(RehearsalView {
            files: files.map(|(path, size)| Placed { path, size }).collect(),
            problems: problems
                .map(|problem| ProblemView::new(problem, &[]))
                .collect(),
        })
    })
    .await
}

#[tauri::command]
pub async fn build_project(
    app: AppHandle,
    window: WebviewWindow,
    project: State<'_, OpenProject>,
    title: String,
) -> Outcome<Option<BuiltView>> {
    let folder = project.get()?;
    in_background(move || {
        let report = check(&folder)?;
        let manifest = report.manifest.as_ref().filter(|_| !report.has_errors());
        let manifest = manifest.ok_or_else(|| Failure::new("projectHasErrors", "it has errors"))?;
        let picked = app
            .dialog()
            .file()
            .set_title(title)
            .set_parent(&window)
            .add_filter("ZIP", &["zip"])
            .set_file_name(file_name(manifest))
            .blocking_save_file();
        let Some(target) = picked.and_then(|file| file.into_path().ok()) else {
            return Ok(None);
        };
        // The dialog has already asked about replacing.
        let built = build(&folder, &target, true)?;
        Ok(Some(BuiltView {
            file: built.path.display().to_string(),
            size: built.size,
            sha256: built.sha256.iter().map(|b| format!("{b:02x}")).collect(),
        }))
    })
    .await
}

/// Imports the package of the project, like any other.
#[tauri::command]
pub async fn add_project(
    file: State<'_, SettingsFile>,
    project: State<'_, OpenProject>,
) -> Outcome<ImportReport> {
    let folder = project.get()?;
    let (package, _keep) = in_background(move || Ok(prepare(&folder)?)).await?;
    import(file, vec![package], None).await
}

/// Opens the folder in the file explorer.
#[tauri::command]
pub async fn show_project(project: State<'_, OpenProject>) -> Outcome<()> {
    let folder = project.get()?;
    in_background(move || show_folder(&folder)).await
}

async fn pick_folder(
    app: AppHandle,
    window: WebviewWindow,
    title: String,
) -> Outcome<Option<PathBuf>> {
    in_background(move || {
        let dialog = app.dialog().file().set_title(title).set_parent(&window);
        let picked = dialog.blocking_pick_folder();
        Ok(picked.and_then(|folder| folder.into_path().ok()))
    })
    .await
}
