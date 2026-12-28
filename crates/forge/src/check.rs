//! Everything that is wrong with a project, and what would go in its package.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use gummi_core::{GameNames, RelativePath};
use gummi_library::{
    Entries, LibraryError, MANIFEST, MAX_MANIFEST_BYTES, Manifest, ManifestError, PackageError,
    PakError, classify, folder_name, has_extension, read_mod,
};

use crate::project::{Files, Project, ProjectFile};
use crate::{CODE_FOLDER, PAK_FOLDER, Result, at};

/// Where UE4SS looks for a library, and what it has to export.
const LIBRARY: &str = r"dlls\main.dll";
const EXPORTS: [&[u8]; 2] = [b"start_mod\0", b"uninstall_mod\0"];
const MAX_LIBRARY_BYTES: u64 = 512 * 1024 * 1024;
const SCRIPT: &str = r"Scripts\main.lua";
/// Files that Unreal keeps together. The first ones describe the others.
const HEADERS: [&str; 2] = ["uasset", "umap"];
const BODIES: [&str; 2] = ["uexp", "ubulk"];
const ASSET_TAG: u32 = 0x9E2A_83C1;
/// Of the files of Unreal 4.18, the newest that the game's engine could read.
const NEWEST_ASSET: u32 = 514;
const BLUEPRINT: &str = "modactor.uasset";
/// What the game's own folder has inside a PAK apart from the project's.
const ENGINE: &str = "Engine";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    NoManifest,
    Manifest(ManifestError),
    UnsafeName,
    /// Another file only differs in capital letters.
    SameName,
    Link,
    TooMany,
    /// There is nothing to install.
    Nothing,
    /// The folder for UE4SS has files, but nothing it would start.
    NoEntryPoint,
    /// It is another program, or it has a manifest of its own.
    HasLoader,
    OutsideGame,
    Blueprint,
    NotAnAsset,
    NotCooked,
    /// Made with an Unreal that is newer than the game's.
    NewerAsset,
    NoHeader,
    NoBody,
    /// It does not have the mark that ends these files.
    CutBody,
    /// The PAK that would be created has the name of one that is already there.
    SamePakName,
    BrokenPak,
    NewerPak(u32),
    EncryptedPak,
    OtherGame,
    NotALibrary,
    NoExports,
    ScriptEncoding,
    NoDocuments,
    NeedsLoader,
    ForcedStart,
    LeftOut,
}

impl Finding {
    pub fn severity(&self) -> Severity {
        match self {
            Self::OtherGame | Self::NewerAsset | Self::CutBody => Severity::Warning,
            Self::NoDocuments | Self::NeedsLoader | Self::ForcedStart | Self::LeftOut => {
                Severity::Note
            }
            _ => Severity::Error,
        }
    }
}

/// Something about the project, with all the files it happens in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub finding: Finding,
    /// From the project's folder. Empty when it is about the whole project.
    pub paths: Vec<String>,
}

#[derive(Default)]
pub struct Findings(Vec<Diagnostic>);

impl Findings {
    pub fn add(&mut self, finding: Finding, path: impl Into<String>) {
        let path = Some(path.into()).filter(|path| !path.is_empty());
        match self.0.iter_mut().find(|known| known.finding == finding) {
            Some(known) => known.paths.extend(path),
            None => self.0.push(Diagnostic {
                finding,
                paths: path.into_iter().collect(),
            }),
        }
    }

    fn has_errors(&self) -> bool {
        self.0
            .iter()
            .any(|known| known.finding.severity() == Severity::Error)
    }

    fn sorted(mut self) -> Vec<Diagnostic> {
        for diagnostic in &mut self.0 {
            diagnostic.paths.sort();
        }
        self.0.sort_by_key(|known| known.finding.severity());
        self.0
    }
}

/// Where a file of the package comes from.
pub(crate) enum Origin {
    File(ProjectFile),
    /// A new PAK with these files.
    Pak(Files),
}

/// A file of the package, as it is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub path: String,
    /// Of the files, before compressing them.
    pub size: u64,
    /// How many files a PAK made from the project has inside.
    pub packed: Option<usize>,
}

pub struct Report {
    /// Only if it is valid.
    pub manifest: Option<Manifest>,
    /// Errors first.
    pub diagnostics: Vec<Diagnostic>,
    pub(crate) contents: BTreeMap<String, Origin>,
}

impl Report {
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|known| known.finding.severity() == Severity::Error)
    }

    pub fn items(&self) -> Vec<Item> {
        let items = self.contents.iter().map(|(path, origin)| match origin {
            Origin::File(file) => Item {
                path: path.clone(),
                size: file.size,
                packed: None,
            },
            Origin::Pak(files) => Item {
                path: path.clone(),
                size: files.values().map(|file| file.size).sum(),
                packed: Some(files.len()),
            },
        });
        items.collect()
    }
}

/// Reads the project. Changes nothing and runs nothing.
pub fn check(root: &Path) -> Result<Report> {
    let mut findings = Findings::default();
    let mut project = at(root, Project::read(root, &mut findings))?;
    let manifest = check_manifest(&project, &mut findings)?;
    // The rest can be checked before the author gives it a name.
    let id = manifest.as_ref().map_or("mod", |manifest| &manifest.id);

    check_content(&project.content, &mut findings)?;
    for (path, file) in &project.paks {
        check_pak(&path.to_string(), &file.source, &mut findings)?;
    }
    check_code(&project.code, &folder_name(id), &mut findings)?;

    let mut contents = BTreeMap::new();
    let mut entries = Entries::new();
    let mut origins = BTreeMap::new();
    if !project.content.is_empty() {
        let name = format!("{id}_P.pak");
        let clash = RelativePath::parse(&name).is_ok_and(|path| project.paks.contains_key(&path));
        if clash {
            findings.add(Finding::SamePakName, name.as_str());
        }
        origins.insert(name, Origin::Pak(std::mem::take(&mut project.content)));
    }
    for (path, file) in std::mem::take(&mut project.paks) {
        origins
            .entry(path.to_string())
            .or_insert(Origin::File(file));
    }
    let folder = folder_name(id);
    for (path, file) in std::mem::take(&mut project.code) {
        let path = format!("{folder}/{path}").replace('\\', "/");
        origins.insert(path, Origin::File(file));
    }
    for (path, origin) in &origins {
        let size = match origin {
            Origin::File(file) => file.size,
            Origin::Pak(files) => files.values().map(|file| file.size).sum(),
        };
        if let Ok(path) = RelativePath::parse(path) {
            entries.insert(path, size);
        }
    }

    // The same question that the launcher asks when it imports the package.
    let names = GameNames::KH3;
    match classify(&entries, id, names.loader_settings, manifest.clone()) {
        Ok(packages) => {
            let used: Vec<_> = packages
                .iter()
                .flat_map(|package| &package.files)
                .map(|(_, from)| from)
                .collect();
            for (path, origin) in origins {
                let known = RelativePath::parse(&path);
                if known.is_ok_and(|path| used.contains(&&path)) {
                    contents.insert(path, origin);
                } else {
                    let path = path.replacen(&folder, CODE_FOLDER, 1).replace('/', "\\");
                    let forced = path.to_lowercase().ends_with(r"\enabled.txt");
                    let finding = if forced {
                        Finding::ForcedStart
                    } else {
                        Finding::NoEntryPoint
                    };
                    findings.add(finding, path);
                }
            }
        }
        // With files that were refused, that is the reason.
        Err(PackageError::Nothing) if origins.is_empty() && findings.has_errors() => {}
        Err(PackageError::Nothing) if origins.is_empty() => findings.add(Finding::Nothing, ""),
        Err(PackageError::Nothing) => findings.add(Finding::NoEntryPoint, CODE_FOLDER),
        Err(PackageError::TooMany) => findings.add(Finding::TooMany, CODE_FOLDER),
        Err(PackageError::OldLoader | PackageError::Ambiguous) => {
            findings.add(Finding::HasLoader, CODE_FOLDER);
        }
    }
    if contents.keys().any(|path| path.contains('/')) {
        findings.add(Finding::NeedsLoader, "");
    }

    if project.documents.is_empty() {
        findings.add(Finding::NoDocuments, "");
    }
    for (path, file) in project.documents {
        contents.insert(path.to_string(), Origin::File(file));
    }
    if let Some(file) = project.manifest {
        contents.insert(MANIFEST.to_owned(), Origin::File(file));
    }
    for path in project.left_out {
        findings.add(Finding::LeftOut, path);
    }
    Ok(Report {
        manifest,
        diagnostics: findings.sorted(),
        contents,
    })
}

fn check_manifest(project: &Project, findings: &mut Findings) -> Result<Option<Manifest>> {
    let Some(file) = &project.manifest else {
        findings.add(Finding::NoManifest, MANIFEST);
        return Ok(None);
    };
    let mut text = Vec::new();
    let source = at(&file.source, File::open(&file.source))?;
    let read = source.take(MAX_MANIFEST_BYTES + 1).read_to_end(&mut text);
    at(&file.source, read)?;
    let checked = match String::from_utf8(text) {
        Ok(text) if text.len() as u64 <= MAX_MANIFEST_BYTES => Manifest::check(&text),
        Ok(_) => Err(vec![ManifestError::Invalid("it is too large".into())]),
        Err(_) => Err(vec![ManifestError::Invalid("it is not UTF-8".into())]),
    };
    match checked {
        Ok(manifest) => Ok(Some(manifest)),
        Err(errors) => {
            for error in errors {
                findings.add(Finding::Manifest(error), MANIFEST);
            }
            Ok(None)
        }
    }
}

fn check_content(content: &Files, findings: &mut Findings) -> Result<()> {
    let is_engine = |path: &RelativePath| {
        let top = path.components().next().unwrap_or_default();
        top.eq_ignore_ascii_case(ENGINE)
    };
    if !content.is_empty() && content.keys().all(is_engine) {
        findings.add(Finding::OtherGame, PAK_FOLDER);
    }
    for (path, file) in content {
        let shown = format!("{PAK_FOLDER}\\{path}");
        let mut parts = path.components();
        let top = parts.next().unwrap_or_default();
        let known = [GameNames::KH3.project, ENGINE]
            .iter()
            .any(|known| known.eq_ignore_ascii_case(top));
        if !known || parts.next().is_none() {
            findings.add(Finding::OutsideGame, shown);
            continue;
        }
        if path.file_name().eq_ignore_ascii_case(BLUEPRINT) {
            findings.add(Finding::Blueprint, shown);
            continue;
        }
        let with = |extension: &str| {
            let text = path.to_string();
            let (stem, _) = text.rsplit_once('.')?;
            RelativePath::parse(&format!("{stem}.{extension}")).ok()
        };
        let has_any = |extensions: &[&str]| {
            let mut paths = extensions.iter().filter_map(|extension| with(extension));
            paths.any(|path| content.contains_key(&path))
        };
        let is_any = |extensions: &[&str]| extensions.iter().any(|e| has_extension(path, e));
        if is_any(&BODIES) && !has_any(&HEADERS) {
            findings.add(Finding::NoHeader, shown);
        } else if has_extension(path, "uexp") {
            if !at(&file.source, ends_with_tag(file))? {
                findings.add(Finding::CutBody, shown);
            }
        } else if is_any(&HEADERS) {
            let mut start = Vec::new();
            let source = at(&file.source, File::open(&file.source))?;
            at(&file.source, source.take(4096).read_to_end(&mut start))?;
            match asset_summary(&start) {
                None => findings.add(Finding::NotAnAsset, shown),
                Some(summary) if u64::from(summary.header_bytes) > file.size => {
                    findings.add(Finding::NotAnAsset, shown);
                }
                Some(summary) if !summary.cooked => findings.add(Finding::NotCooked, shown),
                // The header is all there is, so the rest is in the other file.
                Some(summary)
                    if u64::from(summary.header_bytes) == file.size && !has_any(&["uexp"]) =>
                {
                    findings.add(Finding::NoBody, shown);
                }
                Some(summary) if summary.newer => findings.add(Finding::NewerAsset, shown),
                Some(_) => {}
            }
        }
    }
    Ok(())
}

struct AssetSummary {
    cooked: bool,
    newer: bool,
    header_bytes: u32,
}

/// The first fields of an Unreal asset. `None` if it is something else.
fn asset_summary(bytes: &[u8]) -> Option<AssetSummary> {
    const EDITOR_DATA_REMOVED: u32 = 0x8000_0000;
    let mut rest = bytes;
    let mut number = || -> Option<u32> {
        let (first, others) = rest.split_first_chunk::<4>()?;
        rest = others;
        Some(u32::from_le_bytes(*first))
    };
    if number()? != ASSET_TAG {
        return None;
    }
    let format = number()?.cast_signed();
    if format < -7 {
        // What follows is organised in another way.
        return Some(AssetSummary {
            cooked: true,
            newer: true,
            header_bytes: 0,
        });
    }
    if format > -2 {
        return None;
    }
    if format != -4 {
        number()?;
    }
    let version = number()?;
    let licensee = number()?;
    let custom_versions = number()?;
    // An id and a number each.
    for _ in 0..custom_versions
        .checked_mul(5)
        .filter(|count| *count < 1024)?
    {
        number()?;
    }
    let header_bytes = number()?;
    let length = number()?.cast_signed();
    let bytes = length.unsigned_abs() as usize * if length < 0 { 2 } else { 1 };
    rest = rest.get(bytes..)?;
    let (flags, _) = rest.split_first_chunk::<4>()?;
    // Unreal only leaves out the versions when it prepares files for the game.
    let unversioned = version == 0 && licensee == 0;
    Some(AssetSummary {
        cooked: unversioned || u32::from_le_bytes(*flags) & EDITOR_DATA_REMOVED != 0,
        newer: version > NEWEST_ASSET,
        header_bytes,
    })
}

fn ends_with_tag(file: &ProjectFile) -> io::Result<bool> {
    let mut end = [0; 4];
    if file.size < 4 {
        return Ok(false);
    }
    let mut source = File::open(&file.source)?;
    source.seek(SeekFrom::End(-4))?;
    source.read_exact(&mut end)?;
    Ok(u32::from_le_bytes(end) == ASSET_TAG)
}

fn check_pak(shown: &str, source: &Path, findings: &mut Findings) -> Result<()> {
    let finding = match read_mod(source) {
        Ok(paths) => {
            let folder = format!("{}/", GameNames::KH3.project.to_lowercase());
            if paths.iter().any(|path| path.starts_with(&folder)) {
                return Ok(());
            }
            Finding::OtherGame
        }
        Err(LibraryError::Blueprint) => Finding::Blueprint,
        Err(LibraryError::Pak(PakError::NewerVersion(version))) => Finding::NewerPak(version),
        Err(LibraryError::Pak(PakError::Encrypted)) => Finding::EncryptedPak,
        Err(LibraryError::Pak(PakError::NotAPak | PakError::Damaged | PakError::Empty)) => {
            Finding::BrokenPak
        }
        Err(error) => return Err(error.into()),
    };
    findings.add(finding, shown);
    Ok(())
}

fn check_code(code: &Files, folder: &str, findings: &mut Findings) -> Result<()> {
    let own_name = format!(r"dlls\{folder}.dll");
    let mut libraries = code.iter().filter(|(path, _)| {
        let parent = path.parents().last().unwrap_or_default();
        parent.eq_ignore_ascii_case("dlls") && has_extension(path, "dll")
    });
    let wanted = |path: &RelativePath| {
        let text = path.to_string();
        text.eq_ignore_ascii_case(LIBRARY) || text.eq_ignore_ascii_case(&own_name)
    };
    let entry = libraries.clone().find(|(path, _)| wanted(path));
    if let Some((path, file)) = entry {
        let shown = format!("{CODE_FOLDER}\\{path}");
        match inspect_library(file) {
            Ok(Some(finding)) => findings.add(finding, shown),
            Ok(None) => {}
            Err(error) => return at(&file.source, Err(error)),
        }
    } else if let Some((path, _)) = libraries.next() {
        // UE4SS would not start it, whatever else there is.
        findings.add(Finding::NoEntryPoint, format!("{CODE_FOLDER}\\{path}"));
    }
    for (path, file) in code {
        if has_extension(path, "pak") {
            let shown = format!("{CODE_FOLDER}\\{path}");
            check_pak(&shown, &file.source, findings)?;
        }
        if path.to_string().eq_ignore_ascii_case(SCRIPT) {
            let mut start = Vec::new();
            let source = at(&file.source, File::open(&file.source))?;
            at(&file.source, source.take(3).read_to_end(&mut start))?;
            let marks: [&[u8]; 3] = [b"\xEF\xBB\xBF", b"\xFF\xFE", b"\xFE\xFF"];
            if marks.iter().any(|mark| start.starts_with(mark)) {
                findings.add(Finding::ScriptEncoding, format!("{CODE_FOLDER}\\{path}"));
            }
        }
    }
    Ok(())
}

/// Looks at a library without loading it. The names of the functions have to be there, so if
/// one is missing it cannot work.
fn inspect_library(file: &ProjectFile) -> io::Result<Option<Finding>> {
    const X64: [u8; 2] = 0x8664u16.to_le_bytes();
    let mut bytes = Vec::new();
    let source = File::open(&file.source)?;
    source.take(MAX_LIBRARY_BYTES).read_to_end(&mut bytes)?;
    let place = bytes
        .get(0x3C..0x40)
        .and_then(|place| place.try_into().ok());
    let place = place.map_or(0, u32::from_le_bytes) as usize;
    let header = bytes.get(place..).unwrap_or_default();
    let is_x64 = header.starts_with(b"PE\0\0") && header.get(4..6) == Some(&X64[..]);
    if !bytes.starts_with(b"MZ") || !is_x64 {
        return Ok(Some(Finding::NotALibrary));
    }
    let exports = |name: &[u8]| bytes.windows(name.len()).any(|found| found == name);
    Ok((!EXPORTS.iter().all(|name| exports(name))).then_some(Finding::NoExports))
}
