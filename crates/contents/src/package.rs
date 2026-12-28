//! Decides what is inside an archive or a folder: PAKs, mods with code, or the UE4SS loader
//! that runs them. Pure: it only looks at the names. See docs/codigo.md.

use std::collections::BTreeMap;
use std::path::Path;

use gummi_core::{RelativePath, Role, StoredPath};
use sha1::{Digest, Sha1};

use crate::manifest::Manifest;
use crate::source::Entries;

pub const MANIFEST: &str = "gummihub.json";
/// Mods that UE4SS brings. The rest that come next to it are someone else's.
const BUNDLED_MODS: [&str; 12] = [
    "ActorDumperMod",
    "BPML_GenericFunctions",
    "BPModLoaderMod",
    "CheatManagerEnablerMod",
    "ConsoleCommandsMod",
    "ConsoleEnablerMod",
    "EventViewerMod",
    "Keybinds",
    "KismetDebuggerMod",
    "LineTraceMod",
    "SplitScreenMod",
    "jsbLuaProfilerMod",
];
const BUNDLED_SHARED: [&str; 4] = ["Types.lua", "UEHelpers", "jsbProfiler", "types"];
/// Of those, the ones that every UE4SS brings or that only help while writing a script.
const ALWAYS_SHARED: [&str; 3] = ["Types.lua", "UEHelpers", "types"];
const SHARED: &str = "shared";
/// Every mod of an archive gets the libraries they share.
const MAX_SHARED_COPIES: usize = 20_000;
/// With it a mod would start even when the list of UE4SS says it should not.
const FORCED_START: &str = "enabled.txt";

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PackageError {
    #[error("there is no PAK, Lua or C++ mod inside")]
    Nothing,
    #[error("the UE4SS inside is not organised like version 4")]
    OldLoader,
    #[error("too many mods share too many files")]
    TooMany,
    #[error("there is more than one UE4SS inside, or it has a manifest")]
    Ambiguous,
    #[error("there are no files or scripts of the game inside")]
    NoGameFiles,
    #[error("it changes parts of files of the game in a way that is not known")]
    NeedsMixing,
    #[error("it lacks a file that it needs to change those of the game")]
    MissingPart,
    #[error("it is for another game")]
    AnotherGame,
    #[error("it has a library that the game would run")]
    Library,
    #[error("it has code, which this game cannot run yet")]
    Code,
    #[error("its mod.yml cannot be understood")]
    BadSheet,
}

/// A mod found inside, with the place of each file in the library and in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    pub files: Vec<(StoredPath, RelativePath)>,
    pub manifest: Option<Manifest>,
}

impl Package {
    pub fn has(&self, role: Role) -> bool {
        self.files.iter().any(|(stored, _)| stored.role == role)
    }
}

/// `stem` names what has no folder of its own. `settings` is the name that UE4SS gives to its
/// settings for this game.
pub fn classify(
    entries: &Entries,
    stem: &str,
    settings: &str,
    manifest: Option<Manifest>,
) -> Result<Vec<Package>, PackageError> {
    // The author's name for it does not change when someone renames the archive.
    let stem = manifest.as_ref().map_or(stem, |manifest| &manifest.id);
    let mut found = Vec::new();
    let mut left: Vec<&RelativePath> = entries.keys().collect();
    let shared = take_loader(&mut left, &mut found)?;
    take_settings(&mut left, settings, &mut found);
    take_scripts(&mut left, stem, &shared, &mut found)?;
    take_paks(&left, &mut found);
    if found.is_empty() {
        return Err(PackageError::Nothing);
    }
    match manifest {
        None => Ok(found),
        Some(manifest) => merge(found, manifest).map(|package| vec![package]),
    }
}

/// Finds the loader and removes it from `left`. Returns the shared libraries that came with it
/// but are not its own: the mods next to it need them.
fn take_loader(
    left: &mut Vec<&RelativePath>,
    found: &mut Vec<Package>,
) -> Result<Vec<RelativePath>, PackageError> {
    let named = |path: &RelativePath, name: &str| path.file_name().eq_ignore_ascii_case(name);
    let mut loaders = left.iter().filter(|path| named(path, "UE4SS.dll"));
    let (first, more) = (loaders.next().copied(), loaders.next());
    let Some(library) = first else {
        // Version 2 is a single library with the name of one that this game ships.
        return if left.iter().any(|path| named(path, "xinput1_3.dll")) {
            Err(PackageError::OldLoader)
        } else {
            Ok(Vec::new())
        };
    };
    if more.is_some() {
        return Err(PackageError::Ambiguous);
    }
    let parts: Vec<_> = library.components().collect();
    let depth = match parts.as_slice() {
        [before @ .., folder, _] if folder.eq_ignore_ascii_case("ue4ss") => before.len(),
        _ => return Err(PackageError::OldLoader),
    };
    let base = &parts[..depth];
    let proxy = left
        .iter()
        .find(|path| named(path, "dwmapi.dll") && inside(path, base).is_some_and(|r| r.len() == 1));
    let proxy = (*proxy.ok_or(PackageError::OldLoader)?).clone();

    let mut files = Vec::new();
    let mut shared = Vec::new();
    left.retain(|path| {
        if **path == proxy {
            files.extend(store(Role::Loader, &["dwmapi.dll"], path));
            return false;
        }
        let Some(rest) = inside(path, base) else {
            return true;
        };
        let own = match rest.as_slice() {
            [root, ..] if !root.eq_ignore_ascii_case("ue4ss") => return true,
            [_, mods, name, ..] if mods.eq_ignore_ascii_case("Mods") && rest.len() > 3 => {
                if name.eq_ignore_ascii_case(SHARED) {
                    if !is_one_of(rest[3], &BUNDLED_SHARED) {
                        shared.push((*path).clone());
                        return false;
                    }
                } else if !is_one_of(name, &BUNDLED_MODS) {
                    return true;
                }
                &rest
            }
            _ => &rest,
        };
        if !named(path, FORCED_START) {
            files.extend(store(Role::Loader, own, path));
        }
        false
    });
    found.push(Package {
        name: "UE4SS".to_owned(),
        files,
        manifest: None,
    });
    Ok(shared)
}

/// UE4SS publishes settings for the games it does not understand by itself. The file has a
/// folder for each game.
fn take_settings(left: &mut Vec<&RelativePath>, name: &str, found: &mut Vec<Package>) {
    let is_mark = |parts: &[&str], depth: usize| {
        parts.get(depth).is_some_and(|part| {
            is_one_of(
                part,
                &[
                    "VTableLayout.ini",
                    "MemberVariableLayout.ini",
                    "UE4SS_Signatures",
                ],
            )
        })
    };
    let base = left.iter().find_map(|path| {
        let parts: Vec<_> = path.components().collect();
        let depth = (0..parts.len()).find(|depth| is_mark(&parts, *depth))?;
        let ours = depth == 0 || parts[depth - 1].eq_ignore_ascii_case(name);
        ours.then(|| owned(&parts[..depth]))
    });
    let Some(base) = base else { return };
    let mut files = Vec::new();
    left.retain(|path| {
        let Some(rest) = inside(path, &borrowed(&base)) else {
            return true;
        };
        let wanted = match rest.as_slice() {
            [file] => file.to_ascii_lowercase().ends_with(".ini"),
            [folder, ..] => folder.eq_ignore_ascii_case("UE4SS_Signatures"),
            [] => false,
        };
        if wanted {
            files.extend(store(Role::LoaderSettings, &rest, path));
        }
        !wanted
    });
    found.push(Package {
        name: "UE4SS: Kingdom Hearts III".to_owned(),
        files,
        manifest: None,
    });
}

/// `<name>\Scripts\main.lua` or `<name>\dlls\*.dll`, anywhere. The whole folder is the mod.
fn take_scripts(
    left: &mut Vec<&RelativePath>,
    stem: &str,
    with_loader: &[RelativePath],
    found: &mut Vec<Package>,
) -> Result<(), PackageError> {
    let mut roots: Vec<Vec<String>> = Vec::new();
    for path in left.iter() {
        let parts: Vec<_> = path.components().collect();
        let [root @ .., folder, file] = parts.as_slice() else {
            continue;
        };
        let lua = folder.eq_ignore_ascii_case("scripts") && file.eq_ignore_ascii_case("main.lua");
        let native = folder.eq_ignore_ascii_case("dlls") && has_extension(path, "dll");
        if (lua || native) && !roots.iter().any(|known| same(known, root)) {
            roots.push(owned(root));
        }
    }
    roots.sort_by_key(Vec::len);
    let mut outer: Vec<Vec<String>> = Vec::new();
    for root in roots {
        let contained = |other: &Vec<String>| {
            root.len() > other.len() && same(other, &borrowed(&root[..other.len()]))
        };
        if !outer.iter().any(contained) {
            outer.push(root);
        }
    }

    // Libraries for several mods are in `Mods\shared`, next to them.
    let mut shared: Vec<RelativePath> = with_loader.to_vec();
    if !outer.is_empty() {
        left.retain(|path| {
            let parts: Vec<_> = path.components().collect();
            let is_shared = outer.iter().any(|root| {
                let place = root.len().saturating_sub(1);
                !root.is_empty()
                    && parts.len() > root.len()
                    && same(&root[..place], &parts[..place])
                    && parts[place].eq_ignore_ascii_case(SHARED)
            });
            let own = is_shared && !has_extension(path, "pak");
            let ours = parts.iter().any(|part| is_one_of(part, &ALWAYS_SHARED));
            if own && !ours {
                shared.push((*path).clone());
            }
            !own
        });
    }
    if outer.len().saturating_mul(shared.len()) > MAX_SHARED_COPIES {
        return Err(PackageError::TooMany);
    }
    for root in outer {
        let name = root
            .last()
            .map_or(without_copy_number(stem), String::as_str);
        let folder = folder_name(name);
        let mut files = Vec::new();
        left.retain(|path| {
            // The game only loads a PAK from its own place.
            if has_extension(path, "pak") {
                return true;
            }
            let Some(rest) = inside(path, &borrowed(&root)) else {
                return true;
            };
            if !path.file_name().eq_ignore_ascii_case(FORCED_START) {
                let place: Vec<&str> = [folder.as_str()].into_iter().chain(rest).collect();
                files.extend(store(Role::Script, &place, path));
            }
            false
        });
        for path in &shared {
            let parts: Vec<_> = path.components().collect();
            let start = parts
                .iter()
                .position(|part| part.eq_ignore_ascii_case(SHARED));
            files.extend(start.and_then(|start| store(Role::Script, &parts[start..], path)));
        }
        found.push(Package {
            name: display_name(name),
            files,
            manifest: None,
        });
    }
    Ok(())
}

fn take_paks(left: &[&RelativePath], found: &mut Vec<Package>) {
    let paks: Vec<_> = left
        .iter()
        .filter(|path| has_extension(path, "pak"))
        .collect();
    let mut names: BTreeMap<String, usize> = BTreeMap::new();
    for path in &paks {
        *names.entry(pak_name(path.file_name())).or_default() += 1;
    }
    for path in paks {
        let mut name = pak_name(path.file_name());
        // The same file in several folders: each one is a variant.
        if names.get(&name).is_some_and(|count| *count > 1) {
            let parts: Vec<_> = path.components().collect();
            if let [.., folder, _] = parts.as_slice() {
                name = display_name(&format!("{name} ({folder})"));
            }
        }
        found.push(Package {
            name,
            files: store(Role::Pak, &[path.file_name()], path)
                .into_iter()
                .collect(),
            manifest: None,
        });
    }
}

/// With a manifest, the author says that everything inside is one mod.
fn merge(found: Vec<Package>, manifest: Manifest) -> Result<Package, PackageError> {
    if found
        .iter()
        .any(|package| package.has(Role::Loader) || package.has(Role::LoaderSettings))
    {
        return Err(PackageError::Ambiguous);
    }
    let mut files: BTreeMap<StoredPath, RelativePath> = BTreeMap::new();
    for (stored, source) in found.into_iter().flat_map(|package| package.files) {
        let mut place = stored.clone();
        // Two PAKs with the same name in different folders. The shared libraries repeat too,
        // but those are the same file.
        for copy in 2.. {
            if files.get(&place).is_none_or(|known| *known == source) {
                break;
            }
            if stored.role != Role::Pak {
                return Err(PackageError::Ambiguous);
            }
            let name = format!("{copy}-{}", stored.path);
            place.path = RelativePath::parse(&name).map_err(|_| PackageError::Ambiguous)?;
        }
        files.insert(place, source);
    }
    Ok(Package {
        name: manifest.name.clone(),
        files: files.into_iter().collect(),
        manifest: Some(manifest),
    })
}

pub(crate) fn store(
    role: Role,
    rest: &[&str],
    source: &RelativePath,
) -> Option<(StoredPath, RelativePath)> {
    // Every part comes from a path that was already valid.
    let path = RelativePath::parse(&rest.join("\\")).ok()?;
    Some((StoredPath { role, path }, source.clone()))
}

pub fn has_extension(path: &RelativePath, extension: &str) -> bool {
    Path::new(path.file_name())
        .extension()
        .is_some_and(|found| found.eq_ignore_ascii_case(extension))
}

/// What is left of a path after a folder, if it is inside.
pub(crate) fn inside<'a>(path: &'a RelativePath, folder: &[&str]) -> Option<Vec<&'a str>> {
    let parts: Vec<_> = path.components().collect();
    let (start, rest) = parts.split_at_checked(folder.len())?;
    let equal = start
        .iter()
        .zip(folder)
        .all(|(a, b)| a.to_lowercase() == b.to_lowercase());
    (equal && !rest.is_empty()).then(|| rest.to_vec())
}

fn same(a: &[String], b: &[&str]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| a.to_lowercase() == b.to_lowercase())
}

fn owned(parts: &[&str]) -> Vec<String> {
    parts.iter().map(ToString::to_string).collect()
}

fn borrowed(parts: &[String]) -> Vec<&str> {
    parts.iter().map(String::as_str).collect()
}

pub(crate) fn is_one_of(name: &str, known: &[&str]) -> bool {
    known.iter().any(|known| known.eq_ignore_ascii_case(name))
}

/// UE4SS ignores what follows a dot, and cannot find names with spaces or accents in its list.
pub fn folder_name(name: &str) -> String {
    let safe = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-');
    let clean: String = name
        .chars()
        .map(|c| if safe(c) { c } else { '_' })
        .collect();
    let name = if name.is_ascii() {
        clean
    } else {
        // Otherwise all the names in another alphabet would be the same.
        let hash = Sha1::digest(name);
        format!("{clean}_{:02x}{:02x}{:02x}", hash[0], hash[1], hash[2])
    };
    // Also the names that Windows reserves, such as `con`.
    if name.eq_ignore_ascii_case(SHARED) || RelativePath::parse(&name).is_err() {
        format!("{name}_")
    } else {
        name
    }
}

/// `Arena (1)` is what browsers call a second download of `Arena`.
pub(crate) fn without_copy_number(stem: &str) -> &str {
    let number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let found = stem
        .strip_suffix(')')
        .and_then(|rest| rest.rsplit_once(" ("));
    match found {
        Some((name, copy)) if number(copy) && !name.is_empty() => name,
        _ => stem,
    }
}

/// `Better_Keyblade_P.pak` becomes `Better Keyblade`.
pub fn pak_name(file_name: &str) -> String {
    let stem = Path::new(file_name).file_stem().unwrap_or_default();
    let stem = stem.to_string_lossy();
    display_name(stem.strip_suffix("_P").unwrap_or(&stem))
}

pub(crate) fn display_name(name: &str) -> String {
    let name: String = name
        .replace('_', " ")
        .chars()
        .filter(|character| !character.is_control())
        .take(60)
        .collect();
    match name.trim() {
        "" => "Mod".to_owned(),
        name => name.to_owned(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn look(paths: &[&str]) -> Result<Vec<(String, Vec<String>)>, PackageError> {
        let entries = paths
            .iter()
            .map(|path| (RelativePath::parse(path).unwrap(), 1))
            .collect();
        let found = classify(&entries, "Descarga 1.2", "Kingdom Hearts 3", None)?;
        Ok(found
            .into_iter()
            .map(|package| {
                let files = package.files.iter();
                (package.name, files.map(|(to, _)| to.to_string()).collect())
            })
            .collect())
    }

    fn mods(expected: &[(&str, &[&str])]) -> Vec<(String, Vec<String>)> {
        expected
            .iter()
            .map(|(name, files)| {
                let files = files.iter().map(ToString::to_string).collect();
                (name.to_string(), files)
            })
            .collect()
    }

    #[test]
    fn a_loader_with_someone_elses_mod_is_two_things() {
        let found = look(&[
            "Win64/dwmapi.dll",
            "Win64/readme.txt",
            "Win64/ue4ss/UE4SS.dll",
            "Win64/ue4ss/Mods/mods.txt",
            "Win64/ue4ss/Mods/Keybinds/Scripts/main.lua",
            "Win64/ue4ss/Mods/shared/UEHelpers/UEHelpers.lua",
            "Win64/ue4ss/Mods/shared/Extra/Extra.lua",
            "Win64/ue4ss/Mods/Arena.v1/enabled.txt",
            "Win64/ue4ss/Mods/Arena.v1/dlls/main.dll",
            "Win64/ue4ss/Mods/Arena.v1/config.ini",
        ]);
        let expected = mods(&[
            (
                "UE4SS",
                &[
                    r"loader\dwmapi.dll",
                    r"loader\ue4ss\Mods\Keybinds\Scripts\main.lua",
                    r"loader\ue4ss\Mods\mods.txt",
                    r"loader\ue4ss\Mods\shared\UEHelpers\UEHelpers.lua",
                    r"loader\ue4ss\UE4SS.dll",
                ],
            ),
            (
                "Arena.v1",
                &[
                    r"script\Arena_v1\config.ini",
                    r"script\Arena_v1\dlls\main.dll",
                    r"script\shared\Extra\Extra.lua",
                ],
            ),
        ]);
        assert_eq!(found.unwrap(), expected);
    }

    #[test]
    fn variants_loose_scripts_and_settings_are_recognised() {
        let found = look(&["Red/key_P.pak", "Blue/key_P.pak", "Blue/photo.png"]);
        let expected = mods(&[
            ("key (Blue)", &[r"pak\key_P.pak"]),
            ("key (Red)", &[r"pak\key_P.pak"]),
        ]);
        assert_eq!(found.unwrap(), expected);

        // The PAK of a mod with code goes with the others, and UE4SS brings its own helpers.
        let found = look(&[
            "Mods/Menus/Scripts/main.lua",
            "Mods/Menus/menus.pak",
            "Mods/shared/UEHelpers/UEHelpers.lua",
            "Mods/カメラ/Scripts/main.lua",
            "Mods/マップ/Scripts/main.lua",
        ])
        .unwrap();
        assert_eq!(found[0].1, [r"script\Menus\Scripts\main.lua"]);
        assert_ne!(found[1].1, found[2].1);
        assert_eq!(found[3].1, [r"pak\menus.pak"]);
        assert_eq!(without_copy_number("Arena (1)"), "Arena");
        assert_eq!(folder_name("nul"), "nul_");

        let found = look(&["Scripts/main.lua", "Scripts/util.lua"]);
        let files: &[&str] = &[
            r"script\Descarga_1_2\Scripts\main.lua",
            r"script\Descarga_1_2\Scripts\util.lua",
        ];
        assert_eq!(found.unwrap(), mods(&[("Descarga 1.2", files)]));

        let found = look(&[
            "Another Game/VTableLayout.ini",
            "Kingdom Hearts 3/UE4SS-settings.ini",
            "Kingdom Hearts 3/UE4SS_Signatures/FName_ToString.lua",
            "Kingdom Hearts 3/VTableLayout.ini",
            "Readme.md",
        ]);
        let files: &[&str] = &[
            r"loader-settings\UE4SS-settings.ini",
            r"loader-settings\UE4SS_Signatures\FName_ToString.lua",
            r"loader-settings\VTableLayout.ini",
        ];
        assert_eq!(
            found.unwrap(),
            mods(&[("UE4SS: Kingdom Hearts III", files)])
        );
    }

    #[test]
    fn what_cannot_work_is_refused() {
        for flat in ["UE4SS.dll", "xinput1_3.dll"] {
            let found = look(&["dwmapi.dll", flat, "Mods/mods.txt"]);
            assert_eq!(found, Err(PackageError::OldLoader));
        }
        let twice = look(&["dwmapi.dll", "ue4ss/UE4SS.dll", "old/ue4ss/UE4SS.dll"]);
        assert_eq!(twice, Err(PackageError::Ambiguous));
        let nothing = look(&["setup.exe", "inner.zip"]);
        assert_eq!(nothing, Err(PackageError::Nothing));
    }
}
