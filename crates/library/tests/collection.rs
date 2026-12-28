//! The path of the mods of the games that Steam sells in collections, from their download to
//! the folder that they share and back.
#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use gummi_contents::{is_for, pak};
use gummi_core::{Game, ModId, Problem, Profile, RelativePath};
use gummi_deployment::{Deployment, Request};
use gummi_games::adapter;
use gummi_library::{Library, LibraryError, Originals, PackageError};
use md5::Md5;
use sha1::{Digest, Sha1};
use tempfile::TempDir;

struct World {
    dir: TempDir,
    library: Library,
}

impl World {
    fn new() -> Self {
        Self::of(TempDir::new().unwrap(), Game::KingdomHearts2)
    }

    fn of(dir: TempDir, game: Game) -> Self {
        let library = Library::open(&dir.path().join(game.folder("library")), game).unwrap();
        let world = Self { dir, library };
        for file in ["KINGDOM HEARTS II FINAL MIX.exe", "steam_api64.dll"] {
            write(&world.game().join(file), "original");
        }
        world
    }

    fn game(&self) -> PathBuf {
        self.dir.path().join("game")
    }

    fn bring(&mut self, name: &str, files: &[(&str, &str)]) -> ModId {
        let folder = self.dir.path().join(name);
        for (path, text) in files {
            write(&folder.join(path), text);
        }
        let found = self.library.import(&folder).unwrap().remove(0);
        if found.waits_for_consent {
            let (id, version) = {
                let catalog = &self.library.catalog;
                catalog.version_with(found.content).unwrap().unwrap()
            };
            let profile = self.library.catalog.active_profile().unwrap();
            self.library.catalog.allow(version).unwrap();
            self.library.catalog.set_enabled(profile, id, true).unwrap();
        }
        found.mod_id
    }

    fn profile(&self) -> Profile {
        let id = self.library.catalog.active_profile().unwrap();
        self.library.profile(id).unwrap()
    }

    /// Puts the profile in the game and answers with all that there is in it.
    fn apply(&self) -> BTreeMap<String, String> {
        let rules = adapter(self.library.game());
        let files = self
            .library
            .desired_files(
                &self.profile(),
                &Originals::new(rules.originals(&self.game())),
                |slot| rules.destination(slot),
            )
            .unwrap();
        let request = Request {
            files: &files,
            allowed: &rules.allowed_places().unwrap(),
            resolutions: &BTreeMap::new(),
        };
        let mut deployment = Deployment::open(&self.game()).unwrap();
        let plan = deployment.plan(&request).unwrap();
        deployment.apply(&request, &plan, &|| Ok(())).unwrap();
        let own: Vec<_> = files.iter().map(|file| file.path.clone()).collect();
        assert!(
            rules
                .unrecognised_files(&self.game(), &own)
                .unwrap()
                .is_empty()
        );
        assert!(rules.unlisted_code(&self.game(), &own).unwrap().is_empty());
        read(&self.game())
    }
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn read(root: &Path) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut pending = vec![root.to_owned()];
    while let Some(folder) = pending.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().unwrap() != ".gummihub" {
                    pending.push(path);
                }
            } else {
                let name = path.strip_prefix(root).unwrap().to_str().unwrap();
                let text = String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned();
                found.insert(name.replace('\\', "/"), text);
            }
        }
    }
    found
}

#[test]
fn whole_files_and_scripts_go_in_and_come_out() {
    let mut world = World::new();
    let before = read(&world.game());
    let red = world.bring(
        "Red",
        &[("kh2/obj/P_EX100.mdlx", "red"), ("kh2/msg/a.bar", "a")],
    );
    let blue = world.bring("Blue", &[("KH2/obj/p_ex100.mdlx", "blue")]);
    let script = world.bring("Fast", &[("fast.lua", "script")]);
    let mods = world.library.catalog.mods().unwrap();
    let red_mod = mods.iter().find(|found| found.id == red).unwrap();
    assert_eq!(red_mod.versions[0].file_count, 2);
    let missing = |world: &World| {
        let refused = world.library.problems(&world.profile()).unwrap();
        refused
            .into_iter()
            .map(|problem| match problem {
                Problem::NeedsLoader { name } => name,
                other => panic!("{other:?}"),
            })
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(missing(&world).len(), 3);
    world.bring(
        "openkh",
        &[
            ("Apps/OpenKH.Panacea.dll", "panacea"),
            ("Apps/bass.dll", "sound"),
        ],
    );
    assert_eq!(missing(&world), BTreeSet::from(["Fast".to_owned()]));
    let refused = world
        .library
        .desired_files(&world.profile(), &Originals::default(), |slot| {
            adapter(Game::KingdomHearts2).destination(slot)
        });
    assert!(matches!(refused, Err(LibraryError::Problems(_))));
    world.bring(
        "backend",
        &[("DBGHELP.dll", "lua"), ("LuaBackend.toml", "")],
    );

    let overlaps = world.library.catalog.overlaps(&world.profile()).unwrap();
    assert_eq!(overlaps.len(), 1);
    let winner = overlaps[0].winner;
    assert!([red, blue].contains(&winner));
    let installed = world.apply();
    let mut names: Vec<_> = installed.keys().map(|name| name.to_lowercase()).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "dbghelp.dll",
            "dependencies/bass.dll",
            "gummihub/kh2/msg/a.bar",
            "gummihub/kh2/obj/p_ex100.mdlx",
            "gummihub/kh2/scripts/fast.lua",
            "kingdom hearts ii final mix.exe",
            "luabackend.dll",
            "luabackend.toml",
            "panacea_settings.txt",
            "steam_api64.dll",
        ]
    );
    assert_eq!(installed["DBGHELP.dll"], "panacea");
    assert_eq!(installed["LuaBackend.dll"], "lua");
    assert_eq!(installed["panacea_settings.txt"], "mod_path=./GummiHub\r\n");
    let model = installed.iter().find(|(name, _)| name.ends_with(".mdlx"));
    let expected = if winner == red { "red" } else { "blue" };
    assert_eq!(model.unwrap().1, expected);

    let profile = world.profile().id;
    let catalog = &mut world.library.catalog;
    catalog.set_enabled(profile, winner, false).unwrap();
    catalog.set_enabled(profile, script, false).unwrap();
    let changed = world.apply();
    let model = changed.iter().find(|(name, _)| name.ends_with(".mdlx"));
    assert_ne!(model.unwrap().1, expected);
    assert!(!changed.contains_key("GummiHub/kh2/scripts/fast.lua"));

    for entry in world.profile().entries {
        let catalog = &mut world.library.catalog;
        catalog.set_enabled(profile, entry.mod_id, false).unwrap();
    }
    assert_eq!(world.apply(), before);
}

/// A package of the game with one file, as the game keeps the ones that it does not compress.
fn pack(folder: &Path, name: &str, data: &[u8]) {
    let packages = folder.join(r"Image\dt");
    fs::create_dir_all(&packages).unwrap();
    let index = [Md5::digest(name).as_slice(), &[0; 16]].concat();
    fs::write(packages.join("kh2_first.hed"), index).unwrap();
    let numbers = [data.len() as i32, 0, -2, 0].map(i32::to_le_bytes);
    let package = [numbers.concat().as_slice(), data].concat();
    fs::write(packages.join("kh2_first.pkg"), package).unwrap();
}

/// A table with the bones that hold the weapons, one byte for each character.
fn bones(rows: &[(u8, u8)]) -> String {
    let rows = rows.iter().map(|(id, bone)| [*id, 0, 0, 0, *bone, 0, 0, 0]);
    let head = [1, 0, 0, 0, rows.len() as u8, 0, 0, 0];
    String::from_utf8([head].into_iter().chain(rows).flatten().collect()).unwrap()
}

const BONES: &str = "
assets:
- name: bones.bin
  method: listpatch
  source: [{ name: lists/bones.yml, type: sklt }]
- name: msg/jp/bones.bin
  method: listpatch
  source: [{ name: lists/bones.yml, type: sklt }]
";

#[test]
fn mods_that_change_parts_of_a_file_are_combined() {
    let mut world = World::new();
    let original = bones(&[(1, 10), (2, 20), (3, 30)]);
    pack(&world.game(), "bones.bin", original.as_bytes());
    let before = read(&world.game());
    world.bring("openkh", &[("Apps/OpenKH.Panacea.dll", "panacea")]);
    let of = |id: u8, bone: u8| format!("- {{ CharacterId: {id}, Bone1: {bone} }}\n");
    let mut bring = |name: &str, list: &str| {
        let sheet = format!("title: {name}{BONES}");
        world.bring(name, &[("mod.yml", &sheet), ("lists/bones.yml", list)])
    };
    let first = bring("First", &(of(1, 11) + &of(2, 12)));
    let second = bring("Second", &(of(2, 21) + &of(4, 24)));
    let whole = world.bring("Whole", &[("kh2/bones.bin", &bones(&[(2, 99), (5, 50)]))]);

    let profile = world.profile().id;
    let result = |world: &World| world.apply()["GummiHub/kh2/bones.bin"].clone();
    let set = |world: &mut World, id, on| {
        let catalog = &mut world.library.catalog;
        catalog.set_enabled(profile, id, on).unwrap();
    };
    set(&mut world, whole, false);
    let overlaps = world.library.catalog.overlaps(&world.profile()).unwrap();
    assert_eq!(overlaps.len(), 1);
    assert_eq!(overlaps[0].files, ["bones.bin", "msg/jp/bones.bin"]);
    // Where both change the same row, the one with priority decides.
    let shared = if overlaps[0].winner == first { 12 } else { 21 };
    let both = bones(&[(1, 11), (2, shared), (3, 30), (4, 24)]);
    assert_eq!(result(&world), both);
    set(&mut world, second, false);
    assert_eq!(result(&world), bones(&[(1, 11), (2, 12), (3, 30)]));

    // On top of a whole file, or under it.
    set(&mut world, whole, true);
    let overlaps = world.library.catalog.overlaps(&world.profile()).unwrap();
    let expected = if overlaps[0].winner == first {
        bones(&[(2, 12), (5, 50), (1, 11)])
    } else {
        bones(&[(2, 99), (5, 50)])
    };
    assert_eq!(result(&world), expected);

    let catalog = &world.library.catalog;
    let mods = catalog.mods().unwrap();
    let version = &mods.iter().find(|item| item.id == first).unwrap().versions[0];
    let files = world.library.mixture_files(version).unwrap();
    assert_eq!(files[0].place.path.as_str(), "bones.bin");
    set(&mut world, whole, false);

    // Without the original there is nothing to change.
    let refused = world
        .library
        .desired_files(&world.profile(), &Originals::default(), |slot| {
            adapter(Game::KingdomHearts2).destination(slot)
        });
    assert!(matches!(refused, Err(LibraryError::CannotMix { name, .. }) if name == "First"));

    for entry in world.profile().entries {
        set(&mut world, entry.mod_id, false);
    }
    assert_eq!(world.apply(), before);
}

#[test]
fn playing_another_game_takes_out_the_mods_of_the_first() {
    let mut world = World::new();
    for game in [
        Game::KingdomHearts2,
        Game::KingdomHearts1,
        Game::ReChainOfMemories,
        Game::BirthBySleep,
    ] {
        world = World::of(world.dir, game);
        let (code, name) = (game.code(), format!("Mod of {}", game.code()));
        world.bring(&name, &[(&format!("{code}/raw/{code}.bin"), code)]);
        world.bring(&format!("{name} 2"), &[("a.lua", code)]);
        world.bring("openkh", &[("Apps/OpenKH.Panacea.dll", "panacea")]);
        world.bring(
            "backend",
            &[("DBGHELP.dll", "lua"), ("LuaBackend.toml", "")],
        );
        let installed = world.apply();
        let mods: Vec<_> = installed
            .keys()
            .filter(|path| path.starts_with("GummiHub/"))
            .cloned()
            .collect();
        let own = ["raw", "scripts"];
        let own = own.map(|folder| format!("GummiHub/{code}/{folder}/"));
        assert_eq!(mods.len(), 2);
        assert!(
            mods.iter()
                .zip(&own)
                .all(|(path, own)| path.starts_with(own))
        );
        let settings = &installed["LuaBackend.toml"];
        let executable = adapter(game).steam().executable;
        assert!(settings.contains(&format!("exe = \"{executable}\"")));
        assert!(settings.contains(&format!("\"GummiHub/{code}/scripts\"")));

        let of_kh2 = RelativePath::parse(r"gummihub\KH2\raw\a.bin").unwrap();
        let owner = adapter(game).other_owner(&of_kh2);
        let is_kh2 = game == Game::KingdomHearts2;
        assert_eq!(owner, (!is_kh2).then_some(Game::KingdomHearts2));
    }
}

const PASSAGE: &str = "KINGDOM HEARTS 0.2 Birth by Sleep";

fn pak_of(project: &str) -> Vec<u8> {
    let entry = pak::Entry {
        name: format!("{project}/Content/a.uasset"),
        size: 1,
        sha1: Sha1::digest("a").into(),
    };
    let mut out = Vec::new();
    pak::write(&mut out, &[entry], |_| Ok(&b"a"[..])).unwrap();
    out
}

#[test]
fn the_two_games_of_2_8_take_turns_in_their_folder() {
    let world = World::of(TempDir::new().unwrap(), Game::FragmentaryPassage);
    let paks = world.game().join(PASSAGE).join(r"Content\Paks");
    write(&paks.join("TresGame-WindowsNoEditor.pak"), "original");
    let before = read(&world.game());

    let mut world = World::of(world.dir, Game::DreamDropDistance);
    world.bring("Dream", &[("kh3d/chara/a.bin", "dream")]);
    world.bring("openkh", &[("Apps/OpenKH.Panacea.dll", "panacea")]);
    assert_eq!(world.apply()["GummiHub/kh3d/chara/a.bin"], "dream");

    let mut world = World::of(world.dir, Game::FragmentaryPassage);
    let file = world.dir.path().join("Aqua.pak");
    fs::write(&file, pak_of(PASSAGE)).unwrap();
    world.library.import(&file).unwrap();
    let paths = gummi_library::read_mod(&file).unwrap();
    assert!(is_for(Game::FragmentaryPassage, &paths));
    assert!(!is_for(Game::KingdomHearts3, &paths));
    let code = world.dir.path().join("Code");
    write(&code.join("Fast/Scripts/main.lua"), "script");
    let refused = world.library.import(&code);
    assert!(matches!(
        refused,
        Err(LibraryError::Package(PackageError::Code))
    ));

    let installed = world.apply();
    let added: Vec<_> = installed
        .keys()
        .filter(|path| !before.contains_key(*path))
        .collect();
    let [aqua] = added[..] else {
        panic!("{added:?}")
    };
    let path = RelativePath::parse(aqua).unwrap();
    assert!(aqua.starts_with(&format!("{PASSAGE}/Content/Paks/~GummiHub/")));
    let owner = |game| adapter(game).other_owner(&path);
    assert_eq!(
        owner(Game::DreamDropDistance),
        Some(Game::FragmentaryPassage)
    );
    assert_eq!(owner(Game::FragmentaryPassage), None);
    write(&paks.join("~mods/a.pak"), "");
    let rules = adapter(Game::FragmentaryPassage);
    let left = rules.unrecognised_files(&world.game(), &[path]).unwrap();
    assert_eq!(rules.external_mods(&world.game(), &left).len(), 1);
    fs::remove_dir_all(paks.join("~mods")).unwrap();

    let world = World::of(world.dir, Game::DreamDropDistance);
    let back = world.apply();
    assert!(!back.contains_key(aqua));
    assert_eq!(back["GummiHub/kh3d/chara/a.bin"], "dream");
}

#[test]
fn what_someone_else_left_is_noticed() {
    let world = World::new();
    let rules = adapter(Game::KingdomHearts2);
    write(&world.game().join("version.dll"), "");
    write(&world.game().join("GummiHub/kh2/dll/a.dll"), "");
    let loaders = rules.unrecognised_files(&world.game(), &[]).unwrap();
    assert_eq!(loaders, [PathBuf::from("version.dll")]);
    let asleep = rules.unlisted_code(&world.game(), &[]).unwrap();
    assert_eq!(asleep, [PathBuf::from(r"GummiHub\kh2\dll\a.dll")]);
}
