//! UE4SS, which starts the mods with code. It is brought when one of them is turned on, so that
//! nobody has to look for it. It is always the same version, checked with the hash written here.

use std::path::Path;
use std::sync::Arc;
use std::{fs, io};

use gummi_core::{ModId, Origin, Problem, ProfileId, Provider, Release, Role, WebAddress};
use gummi_library::{Imported, Library};
use gummi_providers::File;
use gummi_storage::{Purpose, Request};
use tauri::State;

use crate::SettingsFile;
use crate::downloads::{DownloadView, list, request};
use crate::explore::Shared;
use crate::mods::{Failure, Outcome, in_background, open_library};

const PROJECT: &str = "UE4SS-RE/RE-UE4SS";
const TAG: &str = "v4.0.0";

const FILE: &str = "UE4SS_v4.0.0.zip";
const SIZE: u64 = 8_758_673;
const SHA256: &str = "251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45";

/// UE4SS cannot find its way in this game without settings. The ones that it publishes are for
/// an older executable and close the Steam one, so GummiHub has its own: docs/codigo.md.
const SETTINGS: [(&str, &str); 7] = [
    ("LICENSE", include_str!("../ue4ss-kh3/LICENSE")),
    (
        "MemberVariableLayout.ini",
        include_str!("../ue4ss-kh3/MemberVariableLayout.ini"),
    ),
    (
        "UE4SS-settings.ini",
        include_str!("../ue4ss-kh3/UE4SS-settings.ini"),
    ),
    (
        "VTableLayout.ini",
        include_str!("../ue4ss-kh3/VTableLayout.ini"),
    ),
    (
        "UE4SS_Signatures/FName_Constructor.lua",
        include_str!("../ue4ss-kh3/UE4SS_Signatures/FName_Constructor.lua"),
    ),
    (
        "UE4SS_Signatures/FName_ToString.lua",
        include_str!("../ue4ss-kh3/UE4SS_Signatures/FName_ToString.lua"),
    ),
    (
        "UE4SS_Signatures/StaticConstructObject.lua",
        include_str!("../ue4ss-kh3/UE4SS_Signatures/StaticConstructObject.lua"),
    ),
];

fn sha256() -> Option<[u8; 32]> {
    let mut bytes = [0; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        let digits = SHA256.get(index * 2..index * 2 + 2)?;
        *byte = u8::from_str_radix(digits, 16).ok()?;
    }
    Some(bytes)
}

fn published() -> Option<(File, Origin)> {
    let place = Release {
        tag: TAG.to_owned(),
        file: FILE.to_owned(),
    };
    let address = format!("https://github.com/{PROJECT}/releases/download/{TAG}/{FILE}");
    let file = File {
        name: FILE.to_owned(),
        address: WebAddress::parse(&address)?,
        size: SIZE,
        // Without it, nothing would say that it is the one that is expected.
        sha256: Some(sha256()?),
        downloads: None,
    };
    let origin = Origin::new(Provider::GitHub, PROJECT, Some(place), None)?;
    Some((file, origin))
}

/// Adds the settings of GummiHub for this game, unless the library already has some.
fn add_settings(library: &mut Library, profile: ProfileId, scratch: &Path) -> Outcome<()> {
    if find(library, Role::LoaderSettings)?.is_some() {
        return Ok(());
    }
    let _ = fs::remove_dir_all(scratch);
    let found = write_settings(scratch)
        .map_err(|error| Failure::new("disk", error.to_string()))
        .and_then(|()| Ok(library.import(scratch)?));
    let _ = fs::remove_dir_all(scratch);
    accept(library, profile, &mut found?)
}

fn write_settings(scratch: &Path) -> io::Result<()> {
    let folder = scratch.join("Kingdom Hearts 3");
    fs::create_dir_all(folder.join("UE4SS_Signatures"))?;
    for (name, text) in SETTINGS {
        fs::write(folder.join(name), text)?;
    }
    Ok(())
}

/// A mod whose code the user has accepted is on, and there is no UE4SS in the library.
pub fn is_lacking(library: &Library, profile: ProfileId) -> Outcome<bool> {
    let used = library.profile(profile)?;
    if !is_needed(library, profile)? {
        return Ok(false);
    }
    let mods = library.catalog.mods()?;
    let mut versions = mods.iter().flat_map(|item| &item.versions);
    let accepted = versions.any(|version| {
        version.has_code()
            && version.allowed
            && used.enabled().any(|entry| entry.version == version.id)
    });
    Ok(accepted && find(library, Role::Loader)?.is_none())
}

fn is_needed(library: &Library, profile: ProfileId) -> Outcome<bool> {
    let problems = library.problems(&library.profile(profile)?)?;
    let needs = |problem: &Problem| matches!(problem, Problem::NeedsLoader { .. });
    Ok(problems.iter().any(needs))
}

fn find(library: &Library, role: Role) -> Outcome<Option<ModId>> {
    let mods = library.catalog.mods()?;
    let mut mods = mods.iter();
    let found = mods.find(|item| item.versions.iter().any(|version| version.has(role)));
    Ok(found.map(|item| item.id))
}

/// Turns on the UE4SS of the library if the mod that was just turned on needs it. Only one that
/// the user already lets run.
pub fn turn_on(library: &mut Library, profile: ProfileId, needed_by: ModId) -> Outcome<()> {
    let mods = library.catalog.mods()?;
    let mut owners = mods.iter().filter(|item| item.id == needed_by);
    let has_code = owners.any(|item| item.versions.iter().any(|version| version.has_code()));
    if !has_code || !is_needed(library, profile)? {
        return Ok(());
    }
    for role in [Role::Loader, Role::LoaderSettings] {
        let Some(id) = find(library, role)? else {
            continue;
        };
        let used = library.profile(profile)?;
        let entry = used.entries.iter().find(|entry| entry.mod_id == id);
        let mods = library.catalog.mods()?;
        let mut versions = mods
            .iter()
            .filter(|item| item.id == id)
            .flat_map(|item| &item.versions);
        // The same one that the list of mods shows.
        let version = match entry {
            Some(entry) => versions.find(|version| version.id == entry.version),
            None => versions.next(),
        };
        if version.is_some_and(|version| version.allowed) {
            library.catalog.set_enabled(profile, id, true)?;
        }
    }
    Ok(())
}

/// Whether it is exactly the file that `bring_loader` asks for.
pub fn is_ours(request: &Request) -> bool {
    request.sha256.is_some()
        && request.sha256 == sha256()
        && request.origin.is_same_project(Provider::GitHub, PROJECT)
}

/// It was accepted together with the mod that needs it.
pub fn accept(library: &mut Library, profile: ProfileId, found: &mut [Imported]) -> Outcome<()> {
    for item in found {
        let Some((id, version)) = library.catalog.version_with(item.content)? else {
            continue;
        };
        library.catalog.use_version(profile, id, version)?;
        library.catalog.allow(version)?;
        library.catalog.set_enabled(profile, id, true)?;
        item.enabled = true;
        item.waits_for_consent = false;
    }
    Ok(())
}

/// Downloads UE4SS and adds its settings for this game, if a mod of the profile needs them.
#[tauri::command]
pub async fn bring_loader(
    settings: State<'_, SettingsFile>,
    network: Shared<'_>,
    profile: i64,
) -> Outcome<Vec<DownloadView>> {
    let (path, network) = (settings.0.clone(), Arc::clone(&network));
    in_background(move || {
        let mut library = open_library(&path)?;
        let downloads = network.downloads()?;
        let profile = ProfileId(profile);
        if is_lacking(&library, profile)? {
            add_settings(&mut library, profile, &path.with_file_name("ue4ss-kh3"))?;
            let (file, origin) = published()
                .ok_or_else(|| Failure::new("other", "the address of UE4SS is not valid"))?;
            let purpose = Purpose::Import;
            downloads.add(&request(
                &library, "UE4SS", &file, origin, purpose, profile.0,
            ))?;
        }
        list(&downloads)
    })
    .await
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use gummi_core::Game;

    fn bring(library: &mut Library, folder: &Path, files: &[&str]) -> Vec<Imported> {
        for file in files {
            let path = folder.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, file).unwrap();
        }
        library.import(folder).unwrap()
    }

    #[test]
    fn what_is_downloaded_is_always_checked() {
        let (file, origin) = published().unwrap();
        assert!(file.sha256.is_some() && file.address.is_secure());
        assert!(origin.is_same_project(Provider::GitHub, PROJECT));
    }

    #[test]
    fn the_settings_of_this_game_are_added_once() {
        let world = tempfile::tempdir().unwrap();
        let mut library =
            Library::open(&world.path().join("library"), Game::KingdomHearts3).unwrap();
        let profile = library.catalog.active_profile().unwrap();
        let scratch = world.path().join("scratch");
        for _ in 0..2 {
            add_settings(&mut library, profile, &scratch).unwrap();
            let mods = library.catalog.mods().unwrap();
            assert_eq!((mods.len(), mods[0].versions.len()), (1, 1));
            assert_eq!(mods[0].name, "UE4SS: Kingdom Hearts III");
            assert!(mods[0].versions[0].has(Role::LoaderSettings) && mods[0].versions[0].allowed);
            let used = library.profile(profile).unwrap();
            assert!(used.enabled().any(|entry| entry.mod_id == mods[0].id));
            assert!(!scratch.exists());
        }
    }

    #[test]
    fn the_loader_comes_with_the_first_mod_that_needs_it() {
        let world = tempfile::tempdir().unwrap();
        let mut library =
            Library::open(&world.path().join("library"), Game::KingdomHearts3).unwrap();
        let profile = library.catalog.active_profile().unwrap();
        let is_on = |library: &Library, id: ModId| {
            let used = library.profile(profile).unwrap();
            used.enabled().any(|entry| entry.mod_id == id)
        };

        let script = bring(
            &mut library,
            &world.path().join("script"),
            &["Menus/Scripts/main.lua"],
        );
        // Nothing is asked for before the user accepts the code.
        assert!(!is_lacking(&library, profile).unwrap());
        library
            .catalog
            .set_enabled(profile, script[0].mod_id, true)
            .unwrap();
        assert!(!is_lacking(&library, profile).unwrap());
        accept(&mut library, profile, &mut script.clone()).unwrap();
        assert!(is_lacking(&library, profile).unwrap());

        let files = ["dwmapi.dll", "ue4ss/UE4SS.dll", "ue4ss/Mods/mods.txt"];
        let mut loader = bring(&mut library, &world.path().join("loader"), &files);
        let id = loader[0].mod_id;
        assert!(!is_lacking(&library, profile).unwrap());
        // One that the user brought and has not accepted does not run by itself.
        turn_on(&mut library, profile, script[0].mod_id).unwrap();
        assert!(!is_on(&library, id));

        accept(&mut library, profile, &mut loader).unwrap();
        assert!(is_on(&library, id) && loader[0].enabled && !loader[0].waits_for_consent);
        // Turned off by hand, another mod without code does not bring it back.
        library.catalog.set_enabled(profile, id, false).unwrap();
        let pak = ModId(i64::MAX);
        turn_on(&mut library, profile, pak).unwrap();
        assert!(!is_on(&library, id));
        // One with code does.
        turn_on(&mut library, profile, script[0].mod_id).unwrap();
        assert!(is_on(&library, id));
    }
}
