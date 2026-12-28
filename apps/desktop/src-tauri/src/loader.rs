//! The programs that start the mods: UE4SS in Kingdom Hearts III, and Panacea and LuaBackend in
//! the games of the 1.5+2.5 collection. They are brought when a mod needs them, so that nobody has to look for
//! them. They are always the same versions, checked with the hashes written here.

use std::path::Path;
use std::sync::Arc;
use std::{fs, io};

use gummi_core::{
    Family, Game, Mod, ModId, ModVersion, Origin, Problem, ProfileId, Provider, Release, Role,
    VersionId, WebAddress,
};
use gummi_library::{Imported, Library};
use gummi_providers::File;
use gummi_storage::{Purpose, Request};
use tauri::State;

use crate::SettingsFile;
use crate::downloads::{DownloadView, list, request};
use crate::explore::Shared;
use crate::mods::{Failure, Outcome, in_background, open_library};

/// A program that starts mods, always in the same version.
struct Program {
    /// What it is in the library.
    role: Role,
    name: &'static str,
    project: &'static str,
    tag: &'static str,
    file: &'static str,
    size: u64,
    sha256: &'static str,
}

const UE4SS: Program = Program {
    role: Role::Loader,
    name: "UE4SS",
    project: "UE4SS-RE/RE-UE4SS",
    tag: "v4.0.0",
    file: "UE4SS_v4.0.0.zip",
    size: 8_758_673,
    sha256: "251ad0d1381a241750e036f5918cbf2b5d7ec58ebc608cb2dd09d459d0c81e45",
};

/// Its download has all the tools of OpenKH, and only this one is kept.
const PANACEA: Program = Program {
    role: Role::Loader,
    name: "OpenKH Panacea",
    project: "OpenKH/OpenKh",
    tag: "release2-1820",
    file: "openkh.zip",
    size: 80_526_920,
    sha256: "18b21a9135589c8be939d3a054397094b50d980fbdd3cef764f5b08e557413a3",
};

const LUA_BACKEND: Program = Program {
    role: Role::ScriptLoader,
    name: "LuaBackend",
    project: "Sirius902/LuaBackend",
    tag: "v1.9.1-hook",
    file: "DBGHELP.zip",
    size: 440_843,
    sha256: "61889ff6f7af080d9f65db8c5ded8e3521311999aaa23e2b62d9cf172d818fd0",
};

fn programs(game: Game) -> &'static [Program] {
    if game == Game::FragmentaryPassage {
        // Its mods have no code.
        return &[];
    }
    match game.family() {
        Family::Unreal => &[UE4SS],
        Family::OpenKh => &[PANACEA, LUA_BACKEND],
    }
}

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

impl Program {
    fn hash(&self) -> Option<[u8; 32]> {
        let mut bytes = [0; 32];
        for (index, byte) in bytes.iter_mut().enumerate() {
            let digits = self.sha256.get(index * 2..index * 2 + 2)?;
            *byte = u8::from_str_radix(digits, 16).ok()?;
        }
        Some(bytes)
    }

    fn published(&self) -> Option<(File, Origin)> {
        let (project, tag, file) = (self.project, self.tag, self.file);
        let place = Release {
            tag: tag.to_owned(),
            file: file.to_owned(),
        };
        let address = format!("https://github.com/{project}/releases/download/{tag}/{file}");
        let file = File {
            name: file.to_owned(),
            address: WebAddress::parse(&address)?,
            size: self.size,
            // Without it, nothing would say that it is the one that is expected.
            sha256: Some(self.hash()?),
            downloads: None,
        };
        let origin = Origin::new(Provider::GitHub, project, Some(place), None)?;
        Some((file, origin))
    }

    fn is_needed_by(&self, version: &ModVersion) -> bool {
        match self.role {
            Role::ScriptLoader => version.has(Role::Script),
            _ => version.needs_loader(),
        }
    }
}

/// Adds the settings of GummiHub for this game, unless the library already has some.
fn add_settings(library: &mut Library, profile: ProfileId, scratch: &Path) -> Outcome<()> {
    if find(library, profile, Role::LoaderSettings)?.is_some() {
        return Ok(());
    }
    let _ = fs::remove_dir_all(scratch);
    let found = write_settings(scratch)
        .map_err(|error| Failure::new("disk", error.to_string()))
        .and_then(|()| Ok(library.import_over(profile, scratch, &[])?));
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

/// A mod that the user lets run is on, and the profile does not have what it needs.
pub fn is_lacking(library: &Library, profile: ProfileId) -> Outcome<bool> {
    Ok(!lacking(library, profile)?.is_empty())
}

fn lacking(library: &Library, profile: ProfileId) -> Outcome<Vec<&'static Program>> {
    let used = library.profile(profile)?;
    if !is_needed(library, profile)? {
        return Ok(Vec::new());
    }
    let mods = library.catalog.mods()?;
    let versions = mods.iter().flat_map(|item| &item.versions);
    let accepted: Vec<_> = versions
        .filter(|version| {
            version.allowed && used.enabled().any(|entry| entry.version == version.id)
        })
        .collect();
    let has = |role: Role| {
        let mut mine = mods
            .iter()
            .filter(|item| used.entries.iter().any(|e| e.mod_id == item.id));
        mine.any(|item| item.versions.iter().any(|version| version.has(role)))
    };
    let mut found = Vec::new();
    for program in programs(library.game()) {
        let is_wanted = accepted.iter().any(|version| program.is_needed_by(version));
        if is_wanted && !has(program.role) {
            found.push(program);
        }
    }
    Ok(found)
}

fn is_needed(library: &Library, profile: ProfileId) -> Outcome<bool> {
    let problems = library.problems(&library.profile(profile)?)?;
    let needs = |problem: &Problem| matches!(problem, Problem::NeedsLoader { .. });
    Ok(problems.iter().any(needs))
}

/// The one of the profile or, if it has none, one that another profile has and may run.
fn find(library: &Library, profile: ProfileId, role: Role) -> Outcome<Option<(ModId, VersionId)>> {
    let mods = library.catalog.mods()?;
    let used = library.profile(profile)?;
    let has_role = |item: &&Mod| item.versions.iter().any(|version| version.has(role));
    for item in mods.iter().filter(has_role) {
        if let Some(entry) = used.entries.iter().find(|entry| entry.mod_id == item.id) {
            return Ok(Some((item.id, entry.version)));
        }
    }
    let mut others = mods.iter().filter(has_role).flat_map(|item| {
        let versions = item.versions.iter();
        versions.map(move |version| (item.id, version))
    });
    let found = others
        .find(|(_, version)| version.has(role) && version.allowed && library.is_available(version));
    Ok(found.map(|(id, version)| (id, version.id)))
}

/// `turn_on` for what was just imported.
pub fn turn_on_for(library: &mut Library, profile: ProfileId, found: &[Imported]) -> Outcome<()> {
    for item in found.iter().filter(|item| item.enabled) {
        turn_on(library, profile, item.mod_id)?;
    }
    Ok(())
}

/// Turns on what the library has of what the mod that was just turned on needs. Only what the
/// user already lets run.
pub fn turn_on(library: &mut Library, profile: ProfileId, needed_by: ModId) -> Outcome<()> {
    let mods = library.catalog.mods()?;
    let versions = mods.iter().filter(|item| item.id == needed_by);
    let versions: Vec<_> = versions.flat_map(|item| &item.versions).collect();
    let is_wanted = |program: &&Program| versions.iter().any(|v| program.is_needed_by(v));
    let wanted = programs(library.game()).iter().filter(is_wanted);
    let mut roles: Vec<_> = wanted.map(|program| program.role).collect();
    if roles.is_empty() || !is_needed(library, profile)? {
        return Ok(());
    }
    roles.push(Role::LoaderSettings);
    for role in roles {
        let Some((id, version)) = find(library, profile, role)? else {
            continue;
        };
        let mods = library.catalog.mods()?;
        let mut versions = mods.iter().flat_map(|item| &item.versions);
        if versions.any(|known| known.id == version && known.allowed) {
            library.catalog.use_version(profile, id, version)?;
            library.catalog.set_enabled(profile, id, true)?;
        }
    }
    Ok(())
}

/// Whether it is exactly the file that `bring_loader` asks for.
pub fn is_ours(request: &Request) -> bool {
    request.sha256.is_some()
        && programs(request.game).iter().any(|program| {
            request.sha256 == program.hash()
                && request
                    .origin
                    .is_same_project(Provider::GitHub, program.project)
        })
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

/// Downloads what the mods of the profile need to work in the game, with GummiHub's settings if
/// that program has none for it.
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
        // Another profile may have it already.
        for entry in library.profile(profile)?.enabled() {
            turn_on(&mut library, profile, entry.mod_id)?;
        }
        for program in lacking(&library, profile)? {
            if program.name == UE4SS.name {
                add_settings(&mut library, profile, &path.with_file_name("ue4ss-kh3"))?;
            }
            let (file, origin) = program
                .published()
                .ok_or_else(|| Failure::new("other", "the address is not valid"))?;
            let (name, purpose) = (program.name, Purpose::Import);
            downloads.add(&request(&library, name, &file, origin, purpose, profile.0))?;
        }
        list(&downloads)
    })
    .await
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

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
        for program in Game::ALL.into_iter().flat_map(programs) {
            let (file, origin) = program.published().unwrap();
            assert!(file.sha256.is_some() && file.address.is_secure());
            assert!(origin.is_same_project(Provider::GitHub, program.project));
        }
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

    #[test]
    fn a_whole_file_only_needs_panacea_and_a_script_both() {
        let world = tempfile::tempdir().unwrap();
        let folder = |name: &str| world.path().join(name);
        let mut library = Library::open(&folder("library"), Game::KingdomHearts2).unwrap();
        let profile = library.catalog.active_profile().unwrap();
        let names = |library: &Library| -> Vec<_> {
            let found = lacking(library, profile).unwrap();
            found.iter().map(|program| program.name).collect()
        };
        assert!(names(&library).is_empty());
        let model = bring(&mut library, &folder("model"), &["kh2/obj/P_EX100.mdlx"]);
        assert!(model[0].enabled && !model[0].waits_for_consent);
        assert_eq!(names(&library), [PANACEA.name]);

        let mut script = bring(&mut library, &folder("script"), &["fast.lua"]);
        assert!(script[0].waits_for_consent);
        accept(&mut library, profile, &mut script).unwrap();
        assert_eq!(names(&library), [PANACEA.name, LUA_BACKEND.name]);

        let files = ["Apps/OpenKH.Panacea.dll"];
        let mut panacea = bring(&mut library, &folder("openkh"), &files);
        accept(&mut library, profile, &mut panacea).unwrap();
        assert_eq!(names(&library), [LUA_BACKEND.name]);
        let files = ["DBGHELP.dll", "LuaBackend.toml"];
        let mut backend = bring(&mut library, &folder("backend"), &files);
        accept(&mut library, profile, &mut backend).unwrap();
        let used = library.profile(profile).unwrap();
        assert!(names(&library).is_empty() && library.problems(&used).unwrap().is_empty());

        // Another profile takes what there is, without downloading it again.
        let other = library.catalog.create_profile("Otro", None).unwrap();
        let model = library.import_over(other, &folder("model"), &[]).unwrap();
        assert_eq!(lacking(&library, other).unwrap().len(), 1);
        turn_on_for(&mut library, other, &model).unwrap();
        let used = library.profile(other).unwrap();
        assert!(lacking(&library, other).unwrap().is_empty() && used.enabled().count() == 2);
    }
}
