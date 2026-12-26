//! Looks at a file that someone wants to share: what GummiHub would install from it, what the
//! game would run, and what should not be there. It says what it sees, not that it is harmless.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;

use gummi_core::{Content, GameNames, RelativePath, Role, StoredFile, StoredPath};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    InsideError, MANIFEST, Result, Source, SourceError, at, classify, content_of, has_extension,
    pak_name, read_manifest, read_mod,
};

const MAX_LISTED: usize = 300;
const MAX_SIGNS: usize = 100;
const MAX_SCRIPT_BYTES: usize = 4 * 1024 * 1024;
const BUFFER_BYTES: usize = 256 * 1024;
/// What Windows runs or opens as a program or as another archive.
const PROGRAMS: [&str; 30] = [
    "exe", "com", "scr", "pif", "msi", "msix", "appx", "bat", "cmd", "ps1", "psm1", "vbs", "vbe",
    "js", "jse", "wsf", "wsh", "hta", "jar", "reg", "lnk", "url", "cpl", "sys", "zip", "rar", "7z",
    "cab", "iso", "gz",
];
/// How programs and other archives begin, whatever name they have.
const BEGINNINGS: [&[u8]; 5] = [b"MZ", b"PK\x03\x04", b"Rar!", b"7z\xBC\xAF", b"MSCF"];
/// What a script can use to reach outside the game. Many good mods use some of it.
const SIGNS: [&str; 15] = [
    "os.execute",
    "os.remove",
    "os.rename",
    "io.popen",
    "io.open",
    "package.loadlib",
    "loadstring",
    "\"ffi\"",
    "'ffi'",
    "socket",
    "http://",
    "https://",
    "powershell",
    "cmd.exe",
    "\\appdata",
];
const COMPILED: &str = "compiled";

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// Of all that is inside, once unpacked.
    pub unpacked: u64,
    /// Of each PAK, that has to be written to be read.
    pub pak: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// What GummiHub would install, by its name.
    pub mods: Vec<String>,
    /// What its author calls it and its version, if it has a manifest.
    pub id: Option<String>,
    pub version: Option<String>,
    pub files: usize,
    pub unpacked: u64,
    /// The game would run it, with the permissions of the person.
    pub code: Vec<String>,
    pub signs: Vec<Sign>,
    /// Documents and the like, that nobody installs.
    pub ignored: Vec<String>,
    /// Its PAKs change something of this game.
    pub for_this_game: bool,
}

/// Something in a script that is worth reading.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sign {
    pub path: String,
    pub line: usize,
    pub text: String,
}

#[derive(Debug)]
pub struct Inspection {
    pub report: Report,
    /// What identifies each of the mods inside, without the UE4SS that may come with them.
    pub contents: Vec<Content>,
}

/// `name` is what whoever shares it calls it. `scratch` is an empty folder.
pub fn inspect(
    path: &Path,
    name: &str,
    game: GameNames,
    limits: Limits,
    scratch: &Path,
) -> Result<Inspection> {
    let mut beginning = Vec::new();
    let file = at(path, File::open(path))?;
    let size = at(path, file.metadata())?.len();
    at(path, file.take(4).read_to_end(&mut beginning))?;
    if beginning.starts_with(b"MZ") {
        return Err(InsideError::Programs(vec![name.to_owned()]));
    }
    let folder = format!("{}/", game.project.to_lowercase());
    let is_ours = |paths: &[String]| paths.iter().any(|path| path.starts_with(&folder));

    if name.to_ascii_lowercase().ends_with(".pak") {
        if size > limits.pak {
            return Err(InsideError::TooLarge);
        }
        let paths = read_mod(path)?;
        let content = read(&mut at(path, File::open(path))?, &mut io::sink(), size);
        return Ok(Inspection {
            report: Report {
                mods: vec![pak_name(name)],
                id: None,
                version: None,
                files: 1,
                unpacked: size,
                code: Vec::new(),
                signs: Vec::new(),
                ignored: Vec::new(),
                for_this_game: is_ours(&paths),
            },
            contents: vec![at(path, content)?.content],
        });
    }
    // Otherwise a program with a ZIP at the end would pass for one.
    if !beginning.starts_with(b"PK") && !beginning.starts_with(b"Rar!") {
        let detail = "it does not begin like a ZIP".to_owned();
        return Err(SourceError::BadArchive(detail).into());
    }
    let (mut source, entries) = Source::open(path)?;
    let unpacked = entries
        .values()
        .fold(0u64, |sum, size| sum.saturating_add(*size));
    let is_pak = |path: &RelativePath| has_extension(path, "pak");
    if unpacked > limits.unpacked
        || entries
            .iter()
            .any(|(path, size)| is_pak(path) && *size > limits.pak)
    {
        return Err(InsideError::TooLarge);
    }
    let named: Vec<String> = entries
        .keys()
        .filter(|path| PROGRAMS.iter().any(|program| has_extension(path, program)))
        .map(ToString::to_string)
        .take(MAX_LISTED)
        .collect();
    if !named.is_empty() {
        return Err(InsideError::Programs(named));
    }
    let manifest = read_manifest(&mut source, &entries)?;
    let stem = Path::new(name).file_stem().unwrap_or_default();
    let stem = stem.to_string_lossy();
    let packages = classify(&entries, &stem, game.loader_settings, manifest.clone())?;
    let mut places: BTreeMap<&RelativePath, &StoredPath> = BTreeMap::new();
    let files = packages.iter().flat_map(|package| &package.files);
    places.extend(files.map(|(place, from)| (from, place)));

    let mut read_files = BTreeMap::new();
    let mut paths = BTreeSet::new();
    let (mut code, mut signs, mut ignored) = (Vec::new(), Vec::new(), Vec::new());
    let mut programs = Vec::new();
    for (path, size) in &entries {
        let role = places.get(path).map(|place| place.role);
        let is_library = has_extension(path, "dll");
        let is_script = has_extension(path, "lua");
        let runs = role.is_some_and(|role| role != Role::Pak) && (is_library || is_script);
        let unpacked = is_pak(path).then(|| scratch.join("inspected.pak"));
        let found = source.read(path, |file| match &unpacked {
            Some(copy) => {
                let found = read(file, &mut File::create(copy)?, *size)?;
                Ok(found)
            }
            None => read(file, &mut io::sink(), *size),
        })?;
        if found.content.size != *size {
            let detail = format!("\"{path}\" does not have the size it says");
            return Err(SourceError::BadArchive(detail).into());
        }
        if let Some(copy) = &unpacked {
            if role.is_some() {
                paths.extend(read_mod(copy)?);
            }
            at(copy, fs::remove_file(copy))?;
        }
        let begins = BEGINNINGS
            .iter()
            .any(|start| found.start.starts_with(start));
        if (begins || is_library) && !(runs && is_library && found.start.starts_with(b"MZ")) {
            programs.push(path.to_string());
        }
        if runs || role == Some(Role::LoaderSettings) {
            code.push(path.to_string());
        }
        if is_script {
            look_for_signs(path, &found.start, &mut signs);
        }
        if role.is_none() && !path.file_name().eq_ignore_ascii_case(MANIFEST) {
            ignored.push(path.to_string());
        }
        read_files.insert(path, found.content);
    }
    if !programs.is_empty() {
        programs.truncate(MAX_LISTED);
        return Err(InsideError::Programs(programs));
    }

    let mut contents = Vec::new();
    for package in &packages {
        if package.has(Role::Loader) || package.has(Role::LoaderSettings) {
            continue;
        }
        let mut files: Vec<StoredFile> = Vec::new();
        for (place, from) in &package.files {
            files.extend(read_files.get(from).map(|content| StoredFile {
                place: place.clone(),
                content: *content,
            }));
        }
        files.sort_by(|a, b| a.place.cmp(&b.place));
        contents.push(content_of(&files, package.manifest.as_ref()));
    }
    let paths: Vec<_> = paths.into_iter().collect();
    code.truncate(MAX_LISTED);
    ignored.truncate(MAX_LISTED);
    Ok(Inspection {
        report: Report {
            mods: packages
                .iter()
                .map(|package| package.name.clone())
                .collect(),
            id: manifest.as_ref().map(|manifest| manifest.id.clone()),
            version: manifest.map(|manifest| manifest.version.to_string()),
            files: entries.len(),
            unpacked,
            code,
            signs,
            ignored,
            for_this_game: paths.is_empty() || is_ours(&paths),
        },
        contents,
    })
}

struct Found {
    content: Content,
    /// What scripts are looked for signs in.
    start: Vec<u8>,
}

/// Never more than it said, even if the archive lies.
fn read(from: &mut dyn Read, to: &mut dyn Write, size: u64) -> io::Result<Found> {
    let mut from = from.take(size.saturating_add(1));
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; BUFFER_BYTES];
    let mut found = 0;
    let mut start = Vec::new();
    loop {
        let read = match from.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let bytes = &buffer[..read];
        hasher.update(bytes);
        to.write_all(bytes)?;
        found += read as u64;
        let room = MAX_SCRIPT_BYTES - start.len();
        start.extend_from_slice(&bytes[..room.min(read)]);
    }
    Ok(Found {
        content: Content {
            size: found,
            sha256: hasher.finalize().into(),
        },
        start,
    })
}

fn look_for_signs(path: &RelativePath, script: &[u8], signs: &mut Vec<Sign>) {
    let mut add = |line, text: &str| {
        if signs.len() < MAX_SIGNS {
            signs.push(Sign {
                path: path.to_string(),
                line,
                text: text.to_owned(),
            });
        }
    };
    if script.starts_with(b"\x1bLua") {
        add(1, COMPILED);
        return;
    }
    let text = String::from_utf8_lossy(script).to_lowercase();
    for (index, line) in text.lines().enumerate() {
        for sign in SIGNS.iter().filter(|sign| line.contains(**sign)) {
            add(index + 1, sign);
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;

    use super::*;

    const GAME: GameNames = GameNames::KH3;
    const LIMITS: Limits = Limits {
        unpacked: 1 << 20,
        pak: 1 << 20,
    };

    fn look(name: &str, bytes: &[u8]) -> Result<Inspection> {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("sent");
        fs::write(&path, bytes).unwrap();
        inspect(&path, name, GAME, LIMITS, dir.path())
    }

    fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = ZipWriter::new(io::Cursor::new(Vec::new()));
        for (name, content) in files {
            writer
                .start_file(*name, SimpleFileOptions::default())
                .unwrap();
            writer.write_all(content).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn it_says_what_would_run_and_what_is_worth_reading() {
        let found = look(
            "Reloj.zip",
            &archive(&[
                ("Reloj/Scripts/main.lua", b"print(1)\nOS.execute('dir')"),
                ("Reloj/dlls/main.dll", b"MZ library"),
                ("leeme.txt", b"hola"),
            ]),
        )
        .unwrap();
        assert_eq!(found.report.mods, ["Reloj"]);
        assert_eq!(found.report.code.len(), 2);
        assert_eq!(found.report.ignored, ["leeme.txt"]);
        let sign = &found.report.signs[0];
        assert_eq!((sign.line, sign.text.as_str()), (2, "os.execute"));
        assert_eq!(found.contents.len(), 1);
    }

    #[test]
    fn programs_are_refused_whatever_they_are_called() {
        let main: (&str, &[u8]) = ("Reloj/Scripts/main.lua", b"print(1)");
        let hidden: [(&str, &[u8]); 5] = [
            ("Reloj/setup.exe", b"anything"),
            ("Reloj/foto.png", b"MZ\x90\x00"),
            ("Reloj/datos.bin", b"PK\x03\x04 another archive"),
            ("Reloj/dlls/main.dll", b"not a library"),
            ("otra/suelta.dll", b"MZ\x90\x00"),
        ];
        for bad in hidden {
            let result = look("Reloj.zip", &archive(&[main, bad]));
            assert!(matches!(result, Err(InsideError::Programs(_))), "{}", bad.0);
        }
        let with_program = [b"MZ program".as_slice(), &archive(&[main])].concat();
        for name in ["Reloj.zip", "Reloj.pak"] {
            let result = look(name, &with_program);
            assert!(matches!(result, Err(InsideError::Programs(_))));
        }
        let prefixed = [b"#!/bin".as_slice(), &archive(&[main])].concat();
        assert!(matches!(
            look("Reloj.zip", &prefixed),
            Err(InsideError::Source(_))
        ));
        let bomb = vec![0; LIMITS.unpacked as usize + 1];
        let result = look("Reloj.zip", &archive(&[main, ("a.txt", &bomb)]));
        assert!(matches!(result, Err(InsideError::TooLarge)));
    }
}
