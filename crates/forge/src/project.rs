//! Looks at the folder of a project and decides what each file is for. Follows no links.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use gummi_core::RelativePath;
use gummi_library::{MANIFEST, MAX_DEPTH, MAX_ENTRIES, has_extension, is_from_macos};

use crate::check::{Finding, Findings};
use crate::{CODE_FOLDER, PAK_FOLDER};

/// Documents at the top that whoever downloads the mod should be able to read.
const DOCUMENTS: [&str; 10] = [
    "readme",
    "leeme",
    "léeme",
    "license",
    "licence",
    "licencia",
    "changelog",
    "cambios",
    "credits",
    "creditos",
];
/// Windows creates them by itself.
const JUNK: [&str; 2] = ["thumbs.db", "desktop.ini"];

#[derive(Debug, Clone)]
pub struct ProjectFile {
    pub source: PathBuf,
    pub size: u64,
}

pub type Files = BTreeMap<RelativePath, ProjectFile>;

/// The files of a project by what they are for. Each path is from its own folder.
#[derive(Default)]
pub struct Project {
    pub manifest: Option<ProjectFile>,
    pub documents: Files,
    pub paks: Files,
    pub content: Files,
    pub code: Files,
    /// Folders and files that do not go in the package.
    pub left_out: Vec<String>,
}

impl Project {
    pub fn read(root: &Path, findings: &mut Findings) -> io::Result<Self> {
        let mut project = Self::default();
        let mut pending = vec![(root.to_owned(), String::new(), 1)];
        let mut count = 0;
        while let Some((folder, prefix, depth)) = pending.pop() {
            for entry in fs::read_dir(&folder)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                let shown = format!("{prefix}{name}");
                let metadata = entry.metadata()?;
                let used = depth > 1
                    || [PAK_FOLDER, CODE_FOLDER]
                        .iter()
                        .any(|known| known.eq_ignore_ascii_case(&name));
                let unused_link = metadata.is_symlink() && !used && !goes_at_the_top(&name);
                if is_hidden(&name) || (metadata.is_dir() && !used) || unused_link {
                    project.left_out.push(shown);
                    continue;
                }
                let Ok(path) = RelativePath::parse(&shown) else {
                    findings.add(Finding::UnsafeName, shown);
                    continue;
                };
                if metadata.is_symlink() {
                    findings.add(Finding::Link, shown);
                    continue;
                }
                count += 1;
                if count > MAX_ENTRIES || depth > MAX_DEPTH {
                    findings.add(Finding::TooMany, shown);
                    return Ok(project);
                }
                if metadata.is_dir() {
                    pending.push((entry.path(), format!("{shown}\\"), depth + 1));
                } else {
                    let file = ProjectFile {
                        source: entry.path(),
                        size: metadata.len(),
                    };
                    project.place(path, file, findings);
                }
            }
        }
        project.left_out.sort();
        Ok(project)
    }

    fn place(&mut self, path: RelativePath, file: ProjectFile, findings: &mut Findings) {
        let text = path.to_string();
        let (files, key) = if let Some((top, rest)) = text.split_once('\\') {
            // Part of a path that was already valid.
            let Ok(rest) = RelativePath::parse(rest) else {
                return;
            };
            if top.eq_ignore_ascii_case(PAK_FOLDER) {
                (&mut self.content, rest)
            } else {
                (&mut self.code, rest)
            }
        } else if text.eq_ignore_ascii_case(MANIFEST) {
            if self.manifest.replace(file).is_some() {
                findings.add(Finding::SameName, text);
            }
            return;
        } else if is_document(&path) {
            (&mut self.documents, path)
        } else if has_extension(&path, "pak") {
            (&mut self.paks, path)
        } else {
            self.left_out.push(text);
            return;
        };
        // Folders can be told to distinguish capital letters, but the game never does.
        if files.insert(key, file).is_some() {
            findings.add(Finding::SameName, text);
        }
    }
}

fn goes_at_the_top(name: &str) -> bool {
    name.eq_ignore_ascii_case(MANIFEST)
        || RelativePath::parse(name)
            .is_ok_and(|path| is_document(&path) || has_extension(&path, "pak"))
}

/// Of the tools of the author or of the system.
fn is_hidden(name: &str) -> bool {
    name.starts_with('.')
        || JUNK.iter().any(|junk| junk.eq_ignore_ascii_case(name))
        || RelativePath::parse(name).is_ok_and(|path| is_from_macos(&path))
}

fn is_document(path: &RelativePath) -> bool {
    let name = path.file_name().to_lowercase();
    let (stem, extension) = name.split_once('.').unwrap_or((&name, "txt"));
    let stem = stem.split(['-', '_']).next().unwrap_or(stem);
    DOCUMENTS.contains(&stem) && matches!(extension, "txt" | "md")
}
