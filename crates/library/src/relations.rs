//! What the mods that are on need from each other, and the order in which UE4SS starts them.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use gummi_core::{Content, Mod, ModVersion, Problem, Role, StoredFile};
use semver::{Version, VersionReq};

use crate::manifest::Manifest;
use crate::{LibraryError, Result};

/// The list of UE4SS, from the folder of the game's executable.
pub const START_LIST: &str = r"ue4ss\Mods\mods.txt";
const SHARED: &str = "shared";

type Enabled<'a> = [(&'a Mod, &'a ModVersion)];

pub fn problems(enabled: &Enabled<'_>) -> Vec<Problem> {
    let mut found = Vec::new();
    if !enabled.iter().any(|(_, version)| version.has(Role::Loader)) {
        let waiting = enabled.iter().filter(|(_, version)| version.has_code());
        found.extend(waiting.map(|(owner, _)| Problem::NeedsLoader {
            name: owner.name.clone(),
        }));
    }
    let known = by_id(enabled);
    for (owner, version) in enabled {
        let Some(manifest) = &version.manifest else {
            continue;
        };
        for (id, range) in &manifest.requires {
            let other = known.get(id.as_str()).map(|index| enabled[*index].1);
            let number = other
                .and_then(|other| other.manifest.as_ref())
                .map(|m| &m.version);
            let fits = number.is_some_and(|number| {
                let (range, number) = (VersionReq::parse(range), Version::parse(number));
                matches!((range, number), (Ok(range), Ok(number)) if range.matches(&number))
            });
            if !fits {
                found.push(Problem::Requires {
                    name: owner.name.clone(),
                    id: id.clone(),
                    range: range.clone(),
                    found: number.cloned(),
                });
            }
        }
        for id in &manifest.incompatible {
            if let Some(index) = known.get(id.as_str()) {
                found.push(Problem::Incompatible {
                    name: owner.name.clone(),
                    other: enabled[*index].0.name.clone(),
                });
            }
        }
    }
    let cycle = cycle(enabled);
    if !cycle.is_empty() {
        found.push(Problem::Cycle {
            names: cycle.iter().map(|i| enabled[*i].0.name.clone()).collect(),
        });
    }

    let mut places = BTreeMap::new();
    let mut pairs = BTreeSet::new();
    for (index, (_, version)) in enabled.iter().enumerate() {
        for file in version
            .files
            .iter()
            .filter(|file| file.place.role == Role::Script)
        {
            let first = places
                .entry(&file.place.path)
                .or_insert((index, file.content));
            if first.0 != index && first.1 != file.content {
                pairs.insert((first.0, index));
            }
        }
    }
    found.extend(pairs.into_iter().map(|(first, second)| Problem::SamePlace {
        name: enabled[first].0.name.clone(),
        other: enabled[second].0.name.clone(),
    }));
    found
}

/// Folders of the mods with code, in the order they should start: the one with the highest
/// priority first, but always after the ones it requires.
pub fn start_order(enabled: &Enabled<'_>) -> Vec<String> {
    let needs = requirements(enabled);
    let mut done = BTreeSet::new();
    let mut order: Vec<String> = Vec::new();
    while done.len() < enabled.len() {
        let next = (0..enabled.len())
            .find(|index| !done.contains(index) && needs[*index].is_subset(&done))
            // Only in a cycle, which is never installed.
            .or_else(|| (0..enabled.len()).find(|index| !done.contains(index)));
        let Some(next) = next else { break };
        done.insert(next);
        for file in &enabled[next].1.files {
            let folder = file.place.path.components().next().unwrap_or_default();
            if file.place.role == Role::Script
                && folder != SHARED
                && !order.iter().any(|known| known == folder)
            {
                order.push(folder.to_owned());
            }
        }
    }
    order
}

/// Adds folders to the list that UE4SS brings. Its key bindings have to stay last.
pub fn start_list(original: &str, folders: &[String]) -> String {
    let original = original.trim_start_matches('\u{feff}');
    let name_of = |line: &str| {
        let (name, _) = line.split_once(':')?;
        Some(name.trim().to_owned())
    };
    let mut lines: Vec<String> = original
        .lines()
        .filter(|line| !name_of(line).is_some_and(|name| folders.contains(&name)))
        .map(str::to_owned)
        .collect();
    let bindings = lines
        .iter()
        .position(|line| name_of(line).is_some_and(|name| name == "Keybinds"));
    let mut place = bindings.unwrap_or(lines.len());
    while place > 0 && bindings.is_some() && lines[place - 1].trim_start().starts_with(';') {
        place -= 1;
    }
    lines.splice(
        place..place,
        folders.iter().map(|name| format!("{name} : 1")),
    );
    lines.join("\r\n") + "\r\n"
}

/// The hash of the list of its files: the same ones give the same result however they were
/// compressed. Described in `docs/gummipack.md`.
pub fn identity(files: &[StoredFile], manifest: Option<&Manifest>) -> Result<Content> {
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
        let hash: String = file
            .content
            .sha256
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let place = file.place.to_string().replace('\\', "/");
        list.push_str(&format!("{hash} {} {place}\n", file.content.size));
    }
    let hashed = gummi_storage::read_content(&mut list.as_bytes()).map_err(io::Error::other);
    let hashed = hashed.map_err(|error| LibraryError::Io {
        path: "".into(),
        error,
    })?;
    Ok(Content {
        size,
        sha256: hashed.sha256,
    })
}

fn by_id<'a>(enabled: &Enabled<'a>) -> BTreeMap<&'a str, usize> {
    let ids = enabled
        .iter()
        .enumerate()
        .filter_map(|(index, (_, version))| {
            let manifest = version.manifest.as_ref()?;
            Some((manifest.id.as_str(), index))
        });
    ids.collect()
}

/// For each mod, the ones that are on and it requires.
fn requirements(enabled: &Enabled<'_>) -> Vec<BTreeSet<usize>> {
    let known = by_id(enabled);
    enabled
        .iter()
        .map(|(_, version)| {
            let requires = version.manifest.iter().flat_map(|m| &m.requires);
            requires
                .filter_map(|(id, _)| known.get(id.as_str()).copied())
                .collect()
        })
        .collect()
}

/// Takes away the mods that need nobody and the ones that nobody needs until there are none.
fn cycle(enabled: &Enabled<'_>) -> BTreeSet<usize> {
    let needs = requirements(enabled);
    let mut left: BTreeSet<usize> = (0..enabled.len()).collect();
    loop {
        let stays = |index: &usize| {
            !needs[*index].is_disjoint(&left)
                && left.iter().any(|other| needs[*other].contains(index))
        };
        let next: BTreeSet<usize> = left.iter().copied().filter(stays).collect();
        if next.len() == left.len() {
            return left;
        }
        left = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_mods_start_before_the_key_bindings() {
        let original = "\u{feff}CheatManagerEnablerMod : 1\r\nArena : 0\r\n\r\n; Built-in keybinds, do not move up!\r\nKeybinds : 1\r\n";
        let list = start_list(original, &["Arena".into(), "Slots".into()]);
        assert_eq!(
            list,
            "CheatManagerEnablerMod : 1\r\n\r\nArena : 1\r\nSlots : 1\r\n; Built-in keybinds, do not move up!\r\nKeybinds : 1\r\n"
        );
        assert_eq!(start_list("", &["Arena".into()]), "Arena : 1\r\n");
    }
}
