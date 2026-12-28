//! The whole life of a mod with synthetic PAKs: library, profiles and installation together.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use gummi_core::{
    DesiredFile, Game, ModId, Origin, Problem, Profile, ProfileId, Provider, RestoreReason,
};
use gummi_deployment::{Deployment, Request, managed};
use gummi_games::kh3;
use gummi_library::{
    ArrivalKind, CATALOG, CatalogError, Library, LibraryError, Originals, PakError, Relocation,
    SourceError,
};
use gummi_packages::Pack;
use sha1::{Digest, Sha1};
use tempfile::TempDir;

const PAKS: &str = r"KINGDOM HEARTS III\Content\Paks";

/// Writes a PAK like Unreal 4.17 does.
fn pak(version: u32, mount: &str, files: &[(&str, &str)]) -> Vec<u8> {
    fn string(out: &mut Vec<u8>, text: &str) {
        if text.is_ascii() {
            out.extend((text.len() as i32 + 1).to_le_bytes());
            out.extend(text.bytes().chain([0]));
        } else {
            let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
            out.extend((-(units.len() as i32)).to_le_bytes());
            out.extend(units.iter().flat_map(|unit| unit.to_le_bytes()));
        }
    }
    let mut data = Vec::new();
    let mut index = Vec::new();
    string(&mut index, mount);
    index.extend((files.len() as u32).to_le_bytes());
    for (name, text) in files {
        let entry = |offset: u64| {
            let mut entry = offset.to_le_bytes().to_vec();
            entry.extend((text.len() as u64).to_le_bytes());
            entry.extend((text.len() as u64).to_le_bytes());
            entry.extend(0u32.to_le_bytes());
            entry.extend(Sha1::digest(text));
            if version >= 3 {
                entry.extend([0; 5]);
            }
            entry
        };
        string(&mut index, name);
        index.extend(entry(data.len() as u64));
        data.extend(entry(0));
        data.extend(text.bytes());
    }
    let offset = data.len() as u64;
    data.extend(&index);
    data.push(0);
    data.extend(0x5A6F_12E1u32.to_le_bytes());
    data.extend(version.to_le_bytes());
    data.extend(offset.to_le_bytes());
    data.extend((index.len() as u64).to_le_bytes());
    data.extend(Sha1::digest(&index));
    data
}

struct World {
    dir: TempDir,
}

impl World {
    fn new() -> Self {
        let world = Self {
            dir: TempDir::new().unwrap(),
        };
        fs::create_dir_all(world.game().join(PAKS).join("~mods")).unwrap();
        fs::write(
            world
                .game()
                .join(PAKS)
                .join("pakchunk0-WindowsNoEditor.pak"),
            "original",
        )
        .unwrap();
        fs::write(
            world.game().join(PAKS).join("~mods/by-hand.pak"),
            "external",
        )
        .unwrap();
        world
    }

    fn game(&self) -> PathBuf {
        self.dir.path().join("game")
    }

    fn library(&self) -> Library {
        Library::open(&self.dir.path().join("library ñ"), Game::KingdomHearts3).unwrap()
    }

    /// A mod that replaces `files` with its own text.
    fn download(&self, name: &str, text: &str, files: &[&str]) -> PathBuf {
        let files: Vec<_> = files.iter().map(|file| (*file, text)).collect();
        let path = self.dir.path().join(name);
        fs::write(
            &path,
            pak(4, "../../../KINGDOM HEARTS III/Content/", &files),
        )
        .unwrap();
        path
    }

    fn import(&self, library: &mut Library, name: &str, text: &str, files: &[&str]) -> ModId {
        let source = self.download(name, text, files);
        let imported = library.import(&source).unwrap();
        assert_eq!(imported[0].arrival, ArrivalKind::New, "{name}");
        imported[0].mod_id
    }

    fn apply(&self, files: &[DesiredFile]) -> u64 {
        let mut deployment = Deployment::open(&self.game()).unwrap();
        let request = Request {
            files,
            allowed: &kh3::allowed_places().unwrap(),
            resolutions: &BTreeMap::new(),
        };
        let plan = deployment.plan(&request).unwrap();
        deployment.apply(&request, &plan, &|| Ok(())).unwrap();
        plan.bytes_to_copy
    }

    fn apply_active(&self, library: &Library) -> u64 {
        self.apply(
            &library
                .desired_files(&active(library), &Originals::default(), kh3::destination)
                .unwrap(),
        )
    }

    /// Every file under the game's PAK folder, by name.
    fn paks(&self) -> BTreeMap<String, Vec<u8>> {
        let root = self.game().join(PAKS);
        let mut found = BTreeMap::new();
        let mut pending = vec![root.clone()];
        while let Some(folder) = pending.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                } else {
                    let name = path.strip_prefix(&root).unwrap().to_str().unwrap();
                    found.insert(name.replace('\\', "/"), fs::read(&path).unwrap());
                }
            }
        }
        found
    }
}

fn active(library: &Library) -> Profile {
    let id = library.catalog.active_profile().unwrap();
    library.profile(id).unwrap()
}

fn names(paks: &BTreeMap<String, Vec<u8>>) -> Vec<&str> {
    paks.keys().map(String::as_str).collect()
}

const VANILLA: [&str; 2] = ["pakchunk0-WindowsNoEditor.pak", "~mods/by-hand.pak"];

#[test]
fn a_mod_is_installed_updated_and_removed_without_touching_anything_else() {
    let world = World::new();
    let vanilla = world.paks();
    assert_eq!(names(&vanilla), VANILLA);
    let mut library = world.library();
    let sword = world.import(&mut library, "Big_Sword_P.pak", "v1", &["Sword.uasset"]);
    let coat = world.import(
        &mut library,
        "coat.pak",
        "coat",
        &["Coat.uasset", "sword.UASSET"],
    );

    // The last one imported wins, and that is the one whose name comes later.
    let overlaps = library.catalog.overlaps(&active(&library)).unwrap();
    assert_eq!((overlaps[0].winner, overlaps[0].loser), (coat, sword));
    assert_eq!(
        overlaps[0].files,
        ["kingdom hearts iii/content/sword.uasset"]
    );
    assert!(world.apply_active(&library) > 0);
    let both = world.paks();
    let [a, b] = [
        "~GummiHub/0001-Big-Sword-1_P.pak",
        "~GummiHub/0002-coat-2_P.pak",
    ];
    assert_eq!(names(&both), [VANILLA[0], a, b, VANILLA[1]]);

    // Changing the order renames files that are already there, without copying them again.
    let profile = active(&library).id;
    library.catalog.set_priority(profile, sword, 0).unwrap();
    assert_eq!(world.apply_active(&library), 0);
    let swapped = world.paks();
    assert_eq!(swapped["~GummiHub/0002-Big-Sword-1_P.pak"], both[a]);
    assert_eq!(swapped["~GummiHub/0001-coat-2_P.pak"], both[b]);

    library.catalog.set_enabled(profile, coat, false).unwrap();
    let v2 = world.download("Big_Sword_v2_P.pak", "v2", &["Sword.uasset"]);
    library.update(profile, sword, &v2).unwrap();
    world.apply_active(&library);
    let updated = world.paks();
    assert_eq!(names(&updated), [VANILLA[0], a, VANILLA[1]]);
    assert_eq!(updated[a], fs::read(&v2).unwrap());

    // Playing without mods changes the game, not the profile.
    world.apply(&[]);
    assert_eq!(world.paks(), vanilla);
    world.apply_active(&library);
    assert_eq!(world.paks(), updated);

    library.remove_mod(sword).unwrap();
    library.remove_mod(coat).unwrap();
    let stored = fs::read_dir(library.root().join("files")).unwrap().count();
    assert_eq!(stored, 0);
    world.apply_active(&library);
    assert_eq!(world.paks(), vanilla);
    assert!(managed(&world.game()).unwrap().is_empty());
}

#[test]
fn profiles_keep_their_own_versions_and_survive_moving_the_library() {
    let world = World::new();
    let mut library = world.library();
    let sword = world.import(&mut library, "sword.pak", "v1", &["Sword.uasset"]);
    let first = active(&library).id;
    let catalog = &mut library.catalog;
    assert!(matches!(
        catalog.create_profile(" PRINCIPAL ", None),
        Err(CatalogError::NameTaken)
    ));
    let second = catalog.create_profile("Árbol", Some(first)).unwrap();
    assert_eq!(catalog.active_profile().unwrap(), second);
    let v2 = world.download("sword2.pak", "v2", &["Sword.uasset"]);
    let newer = library.update(second, sword, &v2).unwrap();
    let older = library.profile(first).unwrap().entries[0].version;
    assert_ne!(older, newer);
    assert!(matches!(
        library.remove_version(first, older),
        Err(LibraryError::Catalog(CatalogError::VersionInUse))
    ));

    // Importing a file again uses that very version, wherever the profile was.
    let v1 = world.dir.path().join("sword.pak");
    library.import(&v1).unwrap();
    assert_eq!(active(&library).entries[0].version, older);
    library.catalog.use_version(second, sword, newer).unwrap();
    let empty = library.catalog.create_profile("Vacío", None).unwrap();
    library.catalog.use_version(empty, sword, older).unwrap();
    assert_eq!(active(&library).enabled().count(), 0);
    library.remove_profile(empty).unwrap();

    // Moving it keeps everything; failing to switch leaves the old one in use.
    let place = world.dir.path().join("elsewhere");
    let failed = library.relocate(&place, |_| Err(LibraryError::Busy));
    assert!(matches!(failed, Err(LibraryError::Busy)));
    assert_eq!(fs::read_dir(&place).unwrap().count(), 0);
    let inside = world.library().root().join("inside");
    assert!(matches!(
        world.library().relocate(&inside, |_| Ok(())),
        Err(LibraryError::Overlapping)
    ));
    fs::remove_dir(inside).unwrap();
    let moved = world.library().relocate(&place, |_| Ok(())).unwrap();
    assert_eq!(moved, Relocation::Moved);
    assert!(!world.dir.path().join("library ñ").exists());
    let mut library = Library::open(&place, Game::KingdomHearts3).unwrap();
    for (profile, version) in [(first, "v1"), (second, "v2")] {
        library.catalog.activate_profile(profile).unwrap();
        world.apply_active(&library);
        let installed = &world.paks()["~GummiHub/0001-sword-1_P.pak"];
        let text = String::from_utf8_lossy(installed);
        assert!(text.contains(version), "{profile:?} has another version");
    }

    // Without its catalog the files are not taken for leftovers.
    let catalog = place.join("library.db");
    drop(library);
    fs::rename(&catalog, place.join("away")).unwrap();
    assert!(matches!(
        Library::open(&place, Game::KingdomHearts3),
        Err(LibraryError::CatalogMissing)
    ));
    fs::rename(place.join("away"), &catalog).unwrap();
    let mut library = Library::open(&place, Game::KingdomHearts3).unwrap();

    assert!(matches!(
        library
            .remove_profile(second)
            .and_then(|()| library.remove_profile(first)),
        Err(LibraryError::Catalog(CatalogError::LastProfile))
    ));
}

#[test]
fn a_mod_is_only_in_the_profile_that_it_was_brought_for() {
    let world = World::new();
    let mut library = world.library();
    let sword = world.import(&mut library, "sword.pak", "v1", &["Sword.uasset"]);
    let first = active(&library).id;
    let second = library.catalog.create_profile("Segundo", None).unwrap();
    let has = |library: &Library, profile| {
        let used = library.profile(profile).unwrap();
        let mine = used
            .entries
            .iter()
            .map(|entry| (entry.mod_id, entry.enabled));
        let brought = library.catalog.versions_in(profile).unwrap().len();
        (mine.collect::<Vec<_>>(), brought)
    };
    let stored = |library: &Library| fs::read_dir(library.root().join("files")).unwrap().count();
    assert_eq!(has(&library, second), (vec![], 0));

    // The same file in another profile, although it is not the active one, is new there.
    library.catalog.activate_profile(first).unwrap();
    let v1 = world.dir.path().join("sword.pak");
    let again = library.import_over(second, &v1, &[]).unwrap();
    assert_eq!(
        (again[0].arrival, again[0].enabled),
        (ArrivalKind::New, true)
    );
    let v2 = world.download("sword2.pak", "v2", &["Sword.uasset"]);
    library.update(second, sword, &v2).unwrap();
    assert_eq!(has(&library, first), (vec![(sword, true)], 1));
    assert_eq!(has(&library, second), (vec![(sword, true)], 2));
    assert_eq!(stored(&library), 2);

    // What only one had goes with it, and the other keeps its own.
    library.take_out(second, sword).unwrap();
    assert_eq!(has(&library, second), (vec![], 0));
    assert_eq!((has(&library, first).1, stored(&library)), (1, 1));
    world.apply_active(&library);
    library.remove_profile(first).unwrap();
    assert_eq!(
        (library.catalog.mods().unwrap().len(), stored(&library)),
        (0, 0)
    );
}

#[test]
fn refuses_files_the_game_could_not_use_and_repairs_damaged_ones() {
    let world = World::new();
    let mut library = world.library();
    let good = pak(
        4,
        "../../../KINGDOM HEARTS III/",
        &[("Content/A.uasset", "a")],
    );
    let file = world.dir.path().join("file.pak");
    let mut refuse = |bytes: &[u8]| {
        fs::write(&file, bytes).unwrap();
        library.import(&file).unwrap_err()
    };
    let pak_error = |error| match error {
        LibraryError::Pak(error) => error,
        other => panic!("{other:?}"),
    };

    assert!(matches!(pak_error(refuse(b"PK zip")), PakError::NotAPak));
    let cut = &good[..good.len() - 1];
    assert!(matches!(pak_error(refuse(cut)), PakError::NotAPak));
    // Cut in the middle, as an interrupted download would be, but with a footer.
    let shorter = &good[10..];
    assert!(matches!(pak_error(refuse(shorter)), PakError::Damaged));
    let mut encrypted = good.clone();
    encrypted[good.len() - 45] = 1;
    assert!(matches!(pak_error(refuse(&encrypted)), PakError::Encrypted));
    let newer = pak(8, "../../../", &[("a", "a")]);
    assert!(matches!(
        pak_error(refuse(&newer)),
        PakError::NewerVersion(8)
    ));
    assert!(matches!(
        pak_error(refuse(&pak(4, "../../../", &[]))),
        PakError::Empty
    ));
    let mut huge = pak(4, "../../../", &[("a", "a")]);
    let size = huge.len() - 28;
    huge[size..size + 8].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(matches!(pak_error(refuse(&huge)), PakError::Damaged));
    let loader = pak(4, "../../../", &[("Content/Mods/X/ModActor.uasset", "a")]);
    assert!(matches!(refuse(&loader), LibraryError::Blueprint));
    assert!(library.catalog.mods().unwrap().is_empty());

    // Unicode names and older versions are fine. A mod for another game is only marked.
    for (version, mount) in [
        (2, "../../../OtherGame/"),
        (3, "../../../KINGDOM HEARTS III/Content"),
    ] {
        fs::write(&file, pak(version, mount, &[("ñandú/A.uasset", mount)])).unwrap();
        library.import(&file).unwrap();
    }
    let mods = library.catalog.mods().unwrap();
    let marks: Vec<_> = mods.iter().map(|m| m.versions[0].for_this_game).collect();
    assert_eq!(marks, [false, true]);

    // A damaged copy is noticed before the game is touched, and importing it again fixes it.
    let repaired = &mods[1].versions[0];
    for stored in fs::read_dir(library.root().join("files")).unwrap() {
        fs::write(stored.unwrap().path(), "damaged").unwrap();
    }
    assert!(matches!(
        library.desired_files(&active(&library), &Originals::default(), kh3::destination),
        Err(LibraryError::Damaged(_))
    ));
    let again = library.import(&file).unwrap();
    assert_eq!(again[0].mod_id, mods[1].id);
    assert_eq!(again[0].arrival, ArrivalKind::Known);
    assert!(library.is_available(repaired));
    assert!(!library.is_available(&mods[0].versions[0]));

    // One that is still missing does not prevent moving the rest.
    let place = world.dir.path().join("moved");
    library.relocate(&place, |_| Ok(())).unwrap();
    let library = Library::open(&place, Game::KingdomHearts3).unwrap();
    assert_eq!(library.catalog.mods().unwrap(), mods);
    assert!(library.is_available(repaired));
}

#[test]
fn a_mod_installed_by_hand_can_be_brought_in() {
    let world = World::new();
    let by_hand = world.game().join(PAKS).join("~mods/by-hand.pak");
    let source = world.download("source.pak", "by hand", &["Hand.uasset"]);
    fs::copy(&source, &by_hand).unwrap();
    let unrecognised = [Path::new(PAKS).join("~mods").join("by-hand.pak")];
    let external = kh3::external_paks(&world.game(), &unrecognised);
    assert_eq!(external.len(), 1);

    let mut library = world.library();
    let imported = library.import(&by_hand).unwrap();
    let adopted = Deployment::open(&world.game())
        .unwrap()
        .adopt(&[(external[0].clone(), imported[0].content)])
        .unwrap();
    assert_eq!(adopted, 1);
    // Already in the installation, so it only changes its name.
    assert_eq!(world.apply_active(&library), 0);
    let paks = world.paks();
    assert_eq!(names(&paks), [VANILLA[0], "~GummiHub/0001-by-hand-1_P.pak"]);

    let profile = active(&library).id;
    library
        .catalog
        .set_enabled(profile, imported[0].mod_id, false)
        .unwrap();
    world.apply_active(&library);
    assert_eq!(names(&world.paks()), [VANILLA[0]]);
}

/// The mods of a profile as another library would receive them.
fn exported(library: &Library, id: ProfileId) -> Pack {
    let pack = Pack {
        id: library.profile(id).unwrap().pack_id,
        name: "Compartido".into(),
        game: "kh3".into(),
        steam_build: None,
        origins: std::collections::BTreeMap::new(),
        mods: library.catalog.references(id).unwrap(),
    };
    Pack::parse(&pack.to_json().unwrap(), "kh3").unwrap()
}

#[test]
fn an_exported_profile_is_reproduced_in_another_library() {
    let sender = World::new();
    let mut library = sender.library();
    let sword = sender.import(&mut library, "sword.pak", "v1", &["Sword.uasset"]);
    let hat = sender.import(&mut library, "hat.pak", "hat", &["Hat.uasset"]);
    sender.import(&mut library, "coat.pak", "coat", &["Coat.uasset"]);
    let id = active(&library).id;
    library.catalog.set_priority(id, sword, 0).unwrap();
    library.catalog.set_enabled(id, hat, false).unwrap();
    let pack = exported(&library, id);
    let names: Vec<_> = pack.mods.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["sword", "coat"]);
    sender.apply_active(&library);

    // Here one file is altered and the other has never been imported.
    let receiver = World::new();
    let mut other = receiver.library();
    let coat = sender.dir.path().join("coat.pak");
    receiver.import(&mut other, "other.pak", "other", &["Other.uasset"]);
    other.import(&coat).unwrap();
    let stored = other.root().join("files");
    for entry in fs::read_dir(&stored).unwrap() {
        let path = entry.unwrap().path();
        let mut bytes = fs::read(&path).unwrap();
        if bytes == fs::read(&coat).unwrap() {
            bytes[60] ^= 1;
            fs::write(&path, bytes).unwrap();
        }
    }
    let before = active(&other);
    let lacking = other.verify(&pack.mods).unwrap();
    assert_eq!(lacking, pack.mods);
    let created = other
        .catalog
        .create_profile_with(&pack.name, &pack.id, &pack.mods)
        .unwrap();
    assert_eq!(active(&other), before);
    let profile = other.profile(created).unwrap();
    assert_eq!((profile.entries.len(), profile.missing.len()), (1, 1));
    assert_eq!(profile.pack_id, pack.id);
    assert_eq!(exported(&other, created), pack);
    assert!(matches!(
        other.desired_files(&profile, &Originals::default(), kh3::destination),
        Err(LibraryError::Incomplete(names)) if names == ["sword"]
    ));

    // Another version of the mod is not accepted in its place.
    let newer = sender.download("sword v2.pak", "v2", &["Sword.uasset"]);
    let refused = other.locate(created, &newer);
    assert!(matches!(refused, Err(LibraryError::NotMissing)));
    let original = sender.dir.path().join("sword.pak");
    other.locate(created, &original).unwrap();
    let still = other.lacking(created).unwrap();
    assert_eq!(still, pack.mods[1..]);
    other.locate(created, &coat).unwrap();
    assert!(other.verify(&pack.mods).unwrap().is_empty());
    assert_eq!(active(&other), before);

    other.catalog.activate_profile(created).unwrap();
    receiver.apply_active(&other);
    let contents = |world: &World| world.paks().into_values().collect::<Vec<_>>();
    assert_eq!(contents(&receiver), contents(&sender));
}

#[test]
fn a_profile_returns_to_a_previous_state() {
    let world = World::new();
    let mut library = world.library();
    let sword = world.import(&mut library, "sword.pak", "v1", &["Sword.uasset"]);
    let coat = world.import(&mut library, "coat.pak", "coat", &["Coat.uasset"]);
    let id = active(&library).id;
    let first = library.catalog.references(id).unwrap();
    let older = active(&library).entries[1].version;
    for _ in 0..2 {
        let applied = RestoreReason::Applied;
        library.catalog.save_restore_point(id, applied).unwrap();
    }
    let points = library.catalog.restore_points(id).unwrap();
    assert_eq!(points.len(), 1);

    let v2 = world.download("sword2.pak", "v2", &["Sword.uasset"]);
    library.update(id, sword, &v2).unwrap();
    library.catalog.set_priority(id, sword, 0).unwrap();
    library.catalog.set_enabled(id, coat, false).unwrap();
    let hat = world.import(&mut library, "hat.pak", "hat", &["Hat.uasset"]);
    let now = library.catalog.references(id).unwrap();
    let difference = library.compare(&first, &now).unwrap();
    assert_eq!(difference.only_before, ["coat"]);
    assert_eq!(difference.only_after, ["hat"]);
    assert_eq!(difference.changed[0].file_after, "sword2.pak");
    assert_eq!(difference.order, None);

    // The version it needs cannot be deleted, although no profile uses it.
    assert!(matches!(
        library.remove_version(id, older),
        Err(LibraryError::Catalog(CatalogError::VersionInUse))
    ));
    library.catalog.restore(id, points[0].id).unwrap();
    assert_eq!(library.catalog.references(id).unwrap(), first);
    let restored = active(&library);
    let hat_entry = restored.entries.iter().find(|entry| entry.mod_id == hat);
    assert!(hat_entry.is_some_and(|entry| !entry.enabled));

    // What was there before restoring is also kept, and a mod uninstalled since is asked for.
    let replaced = library.catalog.restore_points(id).unwrap()[0].clone();
    assert_eq!(
        (replaced.reason, &replaced.mods),
        (RestoreReason::Replaced, &now)
    );
    library.remove_mod(hat).unwrap();
    library.catalog.restore(id, replaced.id).unwrap();
    assert_eq!(active(&library).missing, now[..1]);
    let copy = library.catalog.create_profile("Copia", Some(id)).unwrap();
    let without = library.catalog.create_profile("Sin él", Some(id)).unwrap();
    library.forget_lacking(without).unwrap();
    assert_eq!(library.catalog.references(without).unwrap(), now[1..]);
    assert_eq!(library.catalog.references(copy).unwrap(), now);
    // Importing it by the usual way also completes every profile, in its place.
    let hat_file = world.dir.path().join("hat.pak");
    library.catalog.activate_profile(id).unwrap();
    library.import(&hat_file).unwrap();
    for profile in [id, copy] {
        assert_eq!(library.catalog.references(profile).unwrap(), now);
        assert!(library.profile(profile).unwrap().missing.is_empty());
    }

    // Both versions of one mod cannot be on at the same time.
    let both = [first[1].clone(), now[1].clone()];
    assert!(matches!(
        library.catalog.replace_mods(id, &both),
        Err(CatalogError::SameMod(name)) if name == "sword"
    ));
    assert_eq!(library.catalog.references(id).unwrap(), now);
}

#[test]
fn a_wrong_size_or_another_version_never_hides_what_a_profile_needs() {
    let world = World::new();
    let mut library = world.library();
    let sword = world.import(&mut library, "sword.pak", "v1", &["Sword.uasset"]);
    let first = active(&library).id;
    let mut lying = library.catalog.references(first).unwrap();
    lying[0].content.size += 1;
    assert!(library.verify(&lying).unwrap().is_empty());
    library.catalog.replace_mods(first, &lying).unwrap();
    assert!(library.lacking(first).unwrap().is_empty());

    // The profile needs v2, but has v1 on when v2 arrives through another profile.
    let v2 = world.download("sword2.pak", "v2", &["Sword.uasset"]);
    let other = World::new();
    let mut elsewhere = other.library();
    let source = elsewhere.import(&v2).unwrap();
    let wanted = elsewhere.catalog.references(active(&elsewhere).id).unwrap();
    let second = library
        .catalog
        .create_profile_with("Segundo", &"0".repeat(32), &wanted)
        .unwrap();
    library.catalog.set_enabled(second, sword, true).unwrap();
    let newer = library.update(first, sword, &v2).unwrap();
    assert_eq!(library.lacking(second).unwrap(), wanted);
    assert!(matches!(
        library.locate(second, &v2),
        Err(LibraryError::OtherVersionOn(name)) if name == "sword"
    ));
    library
        .catalog
        .use_version(first, sword, active(&library).entries[0].version)
        .unwrap();
    library.catalog.use_version(second, sword, newer).unwrap();
    assert!(library.lacking(second).unwrap().is_empty());
    let on = library.catalog.references(second).unwrap();
    assert_eq!(on[0].content, source[0].content);
}

#[test]
fn the_state_that_was_just_replaced_is_never_the_one_discarded() {
    let world = World::new();
    let mut library = world.library();
    let id = active(&library).id;
    let mut states = Vec::new();
    for index in 0..11 {
        let name = format!("mod{index}.pak");
        world.import(&mut library, &name, &name, &[&name]);
        states.push(library.catalog.references(id).unwrap());
        let applied = RestoreReason::Applied;
        library.catalog.save_restore_point(id, applied).unwrap();
    }
    let points = library.catalog.restore_points(id).unwrap();
    assert_eq!(points.len(), 10);
    let oldest = points.last().unwrap();
    assert_eq!(oldest.mods, states[1]);
    library.catalog.restore(id, oldest.id).unwrap();
    library.catalog.replace_mods(id, &states[0]).unwrap();
    let applied = RestoreReason::Applied;
    library.catalog.save_restore_point(id, applied).unwrap();
    let points = library.catalog.restore_points(id).unwrap();
    assert_eq!((&points[0].mods, &points[1].mods), (&states[0], &states[1]));
    assert_eq!(points[1].reason, applied);

    let last = points[0].mods.clone();
    for index in 20..32 {
        let name = format!("mod{index}.pak");
        world.import(&mut library, &name, &name, &[&name]);
        let replaced = RestoreReason::Replaced;
        library.catalog.save_restore_point(id, replaced).unwrap();
    }
    let mut points = library.catalog.restore_points(id).unwrap().into_iter();
    // It is the one that was in the game.
    assert!(points.any(|point| point.mods == last));
}

#[test]
fn a_new_archive_updates_the_mods_that_came_in_the_previous_one() {
    let world = World::new();
    let mut library = world.library();
    let bytes = |name, text| fs::read(world.download(name, text, &[name])).unwrap();
    let old: &[(&str, &[u8])] = &[
        ("sword_P.pak", &bytes("s", "1")),
        ("hat_P.pak", &bytes("h", "1")),
    ];
    let found = library.import(&zip(&world, "v1.zip", old)).unwrap();
    let ids: Vec<_> = found.iter().map(|item| item.mod_id).collect();
    let id = active(&library).id;
    library.catalog.set_enabled(id, ids[0], false).unwrap();
    let new: &[(&str, &[u8])] = &[
        ("sword_P.pak", &bytes("s", "2")),
        ("hat_P.pak", &bytes("h", "2")),
        ("coat_P.pak", &bytes("c", "2")),
    ];
    let source = zip(&world, "v2.zip", new);
    let found = library.import_over(id, &source, &ids).unwrap();
    let mut kinds: Vec<_> = found
        .iter()
        .map(|item| (item.name.as_str(), item.arrival, item.enabled))
        .collect();
    kinds.sort_by_key(|(name, ..)| *name);
    let hat_was_off = found.iter().any(|i| i.mod_id == ids[0] && i.name == "hat");
    assert_eq!(
        kinds,
        [
            ("coat", ArrivalKind::New, true),
            ("hat", ArrivalKind::Update, !hat_was_off),
            ("sword", ArrivalKind::Update, hat_was_off),
        ]
    );
    assert_eq!(library.catalog.mods().unwrap().len(), 3);
}

#[test]
fn what_someone_says_never_replaces_the_origin_that_was_seen() {
    let world = World::new();
    let mut library = world.library();
    world.import(&mut library, "sword.pak", "one", &["Sword.uasset"]);
    let sha256 = library.catalog.mods().unwrap()[0].versions[0]
        .content
        .sha256;
    let origin = |project| Origin::new(Provider::GitHub, project, None, None).unwrap();
    let mut say = |project, seen| {
        let catalog = &mut library.catalog;
        catalog.set_origin(sha256, &origin(project), seen).unwrap();
        let known = catalog.origins().unwrap().remove(&sha256).unwrap();
        (known.origin.project().to_owned(), known.seen)
    };
    assert_eq!(say("a/wrong", false), ("a/wrong".to_owned(), false));
    assert_eq!(say("a/right", false), ("a/right".to_owned(), false));
    assert_eq!(say("a/real", true), ("a/real".to_owned(), true));
    assert_eq!(say("a/wrong", false), ("a/real".to_owned(), true));
}

/// A file called `name` with those entries.
fn zip(world: &World, name: &str, entries: &[(&str, &[u8])]) -> PathBuf {
    let path = world.dir.path().join(name);
    let mut archive = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    for (entry, bytes) in entries {
        let options = zip::write::SimpleFileOptions::default();
        archive.start_file(*entry, options).unwrap();
        archive.write_all(bytes).unwrap();
    }
    archive.finish().unwrap();
    path
}

const LOADER_LIST: &str = "ConsoleEnablerMod : 1\r\n; Do not move\r\nKeybinds : 1\r\n";

fn loader<'a>(version: &'a [u8], more: &[(&'a str, &'a [u8])]) -> Vec<(&'a str, &'a [u8])> {
    let mut entries: Vec<(&str, &[u8])> = vec![
        ("dwmapi.dll", b"proxy"),
        ("ue4ss/UE4SS.dll", version),
        ("ue4ss/UE4SS-settings.ini", b"general"),
        ("ue4ss/Mods/mods.txt", LOADER_LIST.as_bytes()),
        ("ue4ss/Mods/Keybinds/Scripts/main.lua", b"keys"),
    ];
    entries.extend(more);
    entries
}

#[test]
fn code_waits_for_consent_and_shares_one_loader() {
    let world = World::new();
    let mut library = world.library();
    let script = zip(
        &world,
        "script.zip",
        &[
            ("Fast.Menus/Scripts/main.lua", b"print()"),
            ("Fast.Menus/enabled.txt", b""),
            ("Fast.Menus/config.ini", b"speed=1"),
        ],
    );
    let imported = library.import(&script).unwrap();
    assert!(imported[0].waits_for_consent && !imported[0].enabled);
    // Whoever only looks at the file knows it by the same content.
    let limits = gummi_contents::Limits {
        unpacked: 1 << 20,
        pak: 1 << 20,
    };
    let looked = gummi_contents::inspect(
        &script,
        "script.zip",
        Game::KingdomHearts3,
        limits,
        world.dir.path(),
    );
    assert_eq!(looked.unwrap().contents, [imported[0].content]);
    let allow = |library: &mut Library, mod_id| {
        let profile = library.catalog.active_profile().unwrap();
        library.catalog.set_enabled(profile, mod_id, true).unwrap();
        let refused =
            library.desired_files(&active(library), &Originals::default(), kh3::destination);
        assert!(matches!(refused, Err(LibraryError::NotAllowed(_))));
        let used = active(library);
        let entry = used.entries.iter().find(|e| e.mod_id == mod_id).unwrap();
        library.catalog.allow(entry.version).unwrap();
    };
    allow(&mut library, imported[0].mod_id);
    let alone = library.desired_files(&active(&library), &Originals::default(), kh3::destination);
    let Err(LibraryError::Problems(problems)) = alone else {
        panic!("it cannot run without the loader");
    };
    let name = "Fast.Menus".to_owned();
    assert_eq!(problems, [Problem::NeedsLoader { name }]);

    let first = zip(&world, "UE4SS_v4.0.0.zip", &loader(b"4.0.0", &[]));
    let first = library.import(&first).unwrap();
    allow(&mut library, first[0].mod_id);
    let settings = zip(
        &world,
        "zCustomGameConfigs.zip",
        &[
            ("Kingdom Hearts 3/UE4SS-settings.ini", b"for this game"),
            ("Kingdom Hearts 3/VTableLayout.ini", b"layout"),
            ("Another/VTableLayout.ini", b"other"),
        ],
    );
    let settings = library.import(&settings).unwrap();
    allow(&mut library, settings[0].mod_id);
    world.apply_active(&library);
    let binaries = world.game().join(r"KINGDOM HEARTS III\Binaries\Win64");
    let read = |file: &str| fs::read_to_string(binaries.join(file)).unwrap();
    assert_eq!(read("dwmapi.dll"), "proxy");
    assert_eq!(read(r"ue4ss\UE4SS-settings.ini"), "for this game");
    assert_eq!(read(r"ue4ss\Mods\Fast_Menus\config.ini"), "speed=1");
    assert!(!binaries.join(r"ue4ss\Mods\Fast_Menus\enabled.txt").exists());
    assert_eq!(
        read(r"ue4ss\Mods\mods.txt"),
        "ConsoleEnablerMod : 1\r\nFast_Menus : 1\r\n; Do not move\r\nKeybinds : 1\r\n"
    );

    // Another mod brings its own UE4SS: it is kept as a version, but not used.
    let bundle = zip(
        &world,
        "arena.zip",
        &loader(b"3.9", &[("ue4ss/Mods/Arena/dlls/main.dll", b"native")]),
    );
    let bundle = library.import(&bundle).unwrap();
    assert_eq!(bundle[0].arrival, ArrivalKind::SpareLoader);
    assert_eq!(bundle[0].mod_id, first[0].mod_id);
    let mods = library.catalog.mods().unwrap();
    let arena = mods.iter().find(|m| m.id == bundle[1].mod_id).unwrap();
    assert!(arena.versions[0].is_native() && arena.versions[0].came_with.is_some());
    allow(&mut library, bundle[1].mod_id);
    world.apply_active(&library);
    assert_eq!(read(r"ue4ss\UE4SS.dll"), "4.0.0");
    assert_eq!(read(r"ue4ss\Mods\Arena\dlls\main.dll"), "native");
    // The last one imported has the highest priority.
    assert!(read(r"ue4ss\Mods\mods.txt").contains("Arena : 1\r\nFast_Menus : 1"));

    // The same files give the same mod however they arrive, so profiles can be shared.
    let folder = world.dir.path().join("unpacked");
    for (file, text) in [("Scripts/main.lua", "print()"), ("config.ini", "speed=1")] {
        let file = folder.join("Fast.Menus").join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let again = library.import(&folder).unwrap();
    assert_eq!(again[0].arrival, ArrivalKind::Known);
    assert_eq!(again[0].content, imported[0].content);

    // Everything survives moving the library and leaves the game when it is turned off.
    let place = world.dir.path().join("moved");
    library.relocate(&place, |_| Ok(())).unwrap();
    let library = Library::open(&place, Game::KingdomHearts3).unwrap();
    assert_eq!(world.apply_active(&library), 0);
    world.apply(&[]);
    assert!(!binaries.exists());
}

#[test]
fn an_archive_gives_its_variants_and_the_author_can_declare_relations() {
    let world = World::new();
    let mut library = world.library();
    let red = fs::read(world.download("a.pak", "red", &["Key.uasset"])).unwrap();
    let blue = fs::read(world.download("b.pak", "blue", &["Key.uasset"])).unwrap();
    let hat = fs::read(world.download("c.pak", "hat", &["Hat.uasset"])).unwrap();
    let variants: &[(&str, &[u8])] = &[
        ("Red/key_P.pak", &red),
        ("Blue/key_P.pak", &blue),
        ("hat_P.pak", &hat),
    ];
    let source = zip(&world, "keys.zip", variants);
    let imported = library.import(&source).unwrap();
    let on: Vec<_> = imported
        .iter()
        .map(|i| (i.name.as_str(), i.enabled))
        .collect();
    assert_eq!(
        on,
        [("key (Blue)", false), ("hat", true), ("key (Red)", false)]
    );

    let manifest = |id: &str, version: &str, more: &str| {
        format!(r#"{{"schema":1,"id":"{id}","name":"{id}","version":"{version}"{more}}}"#)
    };
    let bring = |library: &mut Library, manifest: String, pak: &[u8]| {
        let entries: &[(&str, &[u8])] = &[("gummihub.json", manifest.as_bytes()), ("m.pak", pak)];
        let source = zip(&world, "declared.zip", entries);
        library.import(&source).unwrap().remove(0)
    };
    let needs = r#","requires":{"me.base":"^2.0"}"#;
    bring(&mut library, manifest("me.top", "1.0.0", needs), &red);
    let missing = library.problems(&active(&library)).unwrap();
    assert!(matches!(
        &missing[..],
        [Problem::Requires { found: None, .. }]
    ));
    let old = bring(&mut library, manifest("me.base", "1.0.0", ""), &blue);
    let old_one = library.problems(&active(&library)).unwrap();
    assert!(matches!(&old_one[..], [Problem::Requires { found: Some(v), .. }] if v == "1.0.0"));
    let newer = bring(&mut library, manifest("me.base", "2.1.0", ""), &blue);
    assert_eq!(
        (newer.mod_id, newer.arrival),
        (old.mod_id, ArrivalKind::Update)
    );
    assert_eq!(library.problems(&active(&library)).unwrap(), []);
    world.apply_active(&library);
    assert_eq!(world.paks().len(), VANILLA.len() + 3);

    let profile = active(&library).id;
    let mut other = |id: &str| {
        let text = manifest(id, "3.0.0", "");
        let entries: &[(&str, &[u8])] = &[("gummihub.json", text.as_bytes()), ("m.pak", &hat)];
        library.update(profile, newer.mod_id, &zip(&world, "other.zip", entries))
    };
    assert!(matches!(other("me.new"), Err(LibraryError::AnotherMod(_))));

    let loops = r#","requires":{"me.top":"1"},"incompatible":["me.other"]"#;
    bring(&mut library, manifest("me.base", "2.2.0", loops), &blue);
    bring(&mut library, manifest("me.other", "1.0.0", ""), &hat);
    let problems = library.problems(&active(&library)).unwrap();
    let both = [
        Problem::Incompatible {
            name: "me.base".into(),
            other: "me.other".into(),
        },
        Problem::Cycle {
            names: vec!["me.base".into(), "me.top".into()],
        },
    ];
    assert_eq!(problems, both);
}

#[test]
fn dangerous_archives_are_refused_without_leaving_anything() {
    let world = World::new();
    let mut library = world.library();
    let good = fs::read(world.download("a.pak", "red", &["Key.uasset"])).unwrap();
    for name in [
        "../a.pak",
        "C:/a.pak",
        "/a.pak",
        "x/CON.pak",
        "a.pak:stream",
        "A.PAK",
        "a.pak/b.pak",
    ] {
        let entries: &[(&str, &[u8])] = &[("a.pak", &good), (name, &good)];
        let source = zip(&world, "bad.zip", entries);
        let refused = library.import(&source);
        assert!(matches!(refused, Err(LibraryError::Source(_))), "{name}");
    }
    let rar = world.dir.path().join("mod.rar");
    fs::write(&rar, b"Rar!\x1a\x07\x01\x00").unwrap();
    let refused = library.import(&rar);
    assert!(matches!(
        refused,
        Err(LibraryError::Source(SourceError::OtherArchive))
    ));
    // An archive that says less than it has, or with its contents altered.
    let source = zip(&world, "altered.zip", &[("a.pak", &[7; 5000])]);
    let mut bytes = fs::read(&source).unwrap();
    let central = bytes.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
    bytes[central + 24..central + 28].copy_from_slice(&10u32.to_le_bytes());
    fs::write(&source, &bytes).unwrap();
    assert!(library.import(&source).is_err());
    assert!(library.catalog.mods().unwrap().is_empty());
    let stored = fs::read_dir(library.root().join("files")).unwrap();
    assert_eq!(stored.count(), 0);
}

#[test]
fn a_mod_can_replace_what_the_loader_brings_and_there_is_never_a_second_one() {
    let world = World::new();
    let mut library = world.library();
    let old = zip(&world, "old.zip", &loader(b"4.0.0", &[]));
    let new = zip(&world, "new.zip", &loader(b"4.0.1", &[]));
    let keys = zip(
        &world,
        "keys.zip",
        &[
            ("Keybinds/Scripts/main.lua", b"my keys"),
            ("__MACOSX/Keybinds/Scripts/._main.lua", b"finder"),
            ("__MACOSX/._key_P.pak", b"finder"),
        ],
    );
    let first = library.import(&old).unwrap()[0].mod_id;
    let imported = library.import(&keys).unwrap();
    assert_eq!(imported.len(), 1);
    let profile = library.catalog.active_profile().unwrap();
    for mod_id in [first, imported[0].mod_id] {
        library.catalog.set_enabled(profile, mod_id, true).unwrap();
    }
    for entry in active(&library).entries {
        library.catalog.allow(entry.version).unwrap();
    }
    let desired = library
        .desired_files(&active(&library), &Originals::default(), kh3::destination)
        .unwrap();
    let place = r"ue4ss\Mods\Keybinds\Scripts\main.lua";
    let keys = desired
        .iter()
        .find(|file| file.path.as_str().ends_with(place))
        .unwrap();
    assert_eq!(fs::read(&keys.source).unwrap(), b"my keys");

    // Someone else's profile asks for another version of the loader.
    let other = World::new();
    let mut theirs = other.library();
    let theirs_id = theirs.import(&new).unwrap()[0].mod_id;
    let shared = theirs.catalog.active_profile().unwrap();
    theirs.catalog.set_enabled(shared, theirs_id, true).unwrap();
    let pack = exported(&theirs, shared);
    let received = library
        .catalog
        .create_profile_with(&pack.name, &pack.id, &pack.mods)
        .unwrap();
    library.locate(received, &new).unwrap();
    let mods = library.catalog.mods().unwrap();
    let loaders: Vec<_> = mods
        .iter()
        .filter(|m| m.versions.iter().any(|v| v.has(gummi_core::Role::Loader)))
        .collect();
    assert_eq!(loaders.len(), 1);
    assert_eq!(loaders[0].versions.len(), 2);
}

#[test]
fn renaming_an_archive_does_not_make_another_mod() {
    let world = World::new();
    let mut library = world.library();
    let manifest = br#"{"schema":1,"id":"author.arena","name":"Arena","version":"1.0.0"}"#;
    let described: [(&str, &[u8]); 2] =
        [("gummihub.json", manifest), ("Scripts/main.lua", b"arena")];
    let plain: [(&str, &[u8]); 1] = [("Scripts/main.lua", b"plain")];
    for (entries, names) in [
        (&described[..], ["arena.zip", "other name.zip"]),
        (&plain[..], ["Plain.zip", "Plain (1).zip"]),
    ] {
        let [first, second] = names.map(|name| {
            let archive = zip(&world, name, entries);
            library.import(&archive).unwrap().remove(0)
        });
        assert_eq!(second.arrival, ArrivalKind::Known);
        assert_eq!(second.mod_id, first.mod_id);
    }
}

/// Only says how long it takes: `cargo test -p gummi-library --release -- --ignored --nocapture`
#[test]
#[ignore = "it measures, and writes 1 GB"]
fn how_long_a_change_of_profile_takes() {
    const MODS: usize = 100;
    let world = World::new();
    let mut library = world.library();
    let start = Instant::now();
    let mods: Vec<_> = (0..MODS)
        .map(|n| {
            let text = format!("{n:08}").repeat(5 << 17);
            let file = format!("Characters/{n}.uasset");
            world.import(&mut library, &format!("Mod {n}_P.pak"), &text, &[&file])
        })
        .collect();
    println!("{MODS} mods of 5 MiB imported in {:?}", start.elapsed());
    let first = library.catalog.active_profile().unwrap();
    let second = library.catalog.create_profile("Other", None).unwrap();
    for (n, id) in mods.into_iter().enumerate() {
        let profile = if n % 2 == 0 { first } else { second };
        library.catalog.set_enabled(profile, id, true).unwrap();
        library
            .catalog
            .set_enabled(if n % 2 == 0 { second } else { first }, id, false)
            .unwrap();
    }
    for profile in [first, second, first, second, second] {
        library.catalog.activate_profile(profile).unwrap();
        let start = Instant::now();
        let copied = world.apply_active(&library);
        println!("{} MiB changed in {:?}", copied >> 20, start.elapsed());
    }
}

#[test]
fn a_library_is_only_of_the_game_that_it_was_made_for() {
    let folder = TempDir::new().unwrap();
    let library = folder.path().join("library");
    drop(Library::open(&library, Game::KingdomHearts3).unwrap());
    // As the library of another game would be.
    let catalog = library.join(CATALOG);
    fs::remove_file(&catalog).unwrap();
    drop(gummi_storage::Catalog::open(&catalog, "other").unwrap());
    let refused = Library::open(&library, Game::KingdomHearts3).err();
    assert!(refused.unwrap().to_string().contains("another game: other"));
}
