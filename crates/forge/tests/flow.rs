#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use gummi_core::{Language, Problem};
use gummi_forge::{
    Draft, Finding, ForgeError, Severity, Template, build, check, conflicts, create, prepare,
    rehearse, suggest_id,
};
use gummi_games::kh3;
use gummi_library::{Library, ManifestError, ManifestField};
use tempfile::tempdir;

const GAME: &str = "pak/KINGDOM HEARTS III/Content";

fn draft(id: &str) -> Draft {
    Draft {
        id: id.into(),
        name: "Espada dorada".into(),
        version: "1.2.0".into(),
        ..Draft::default()
    }
}

fn put(root: &Path, path: &str, content: &[u8]) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

/// The start of an Unreal asset, without versions, and `flags`.
fn asset(version: u32, flags: u32, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let header = 24 + 4 + 4 + 5 + 4;
    for number in [0x9E2A_83C1, (-7i32).cast_unsigned(), 0, version, 0, 0] {
        out.extend(number.to_le_bytes());
    }
    out.extend(u32::to_le_bytes(header));
    out.extend(5u32.to_le_bytes());
    out.extend(b"None\0");
    out.extend(flags.to_le_bytes());
    out.extend(body);
    out
}

fn found(root: &Path) -> Vec<(Finding, Vec<String>)> {
    let diagnostics = check(root).unwrap().diagnostics;
    let found = diagnostics.into_iter().map(|d| (d.finding, d.paths));
    found.collect()
}

#[test]
fn the_same_project_always_gives_the_same_package() {
    let folder = tempdir().unwrap();
    let mut packages = Vec::new();
    for name in ["one", "another ñ"] {
        let project = folder.path().join(name);
        let template = Template::Content;
        create(
            &project,
            template,
            &draft("autora.espada"),
            Language::Spanish,
        )
        .unwrap();
        // The order in which they are created does not matter.
        let mut files = [("b.uasset", 0), ("B2.uasset", 0), ("a/é.uasset", 0)];
        if name == "one" {
            files.reverse();
        }
        for (file, version) in files {
            put(
                &project,
                &format!("{GAME}/{file}"),
                &asset(version, 0, b"x"),
            );
        }
        let output = folder.path().join(format!("{name}.zip"));
        let built = build(&project, &output, false).unwrap();
        packages.push((fs::read(&output).unwrap(), built.sha256));

        assert!(matches!(
            build(&project, &output, false),
            Err(ForgeError::Exists)
        ));
        let inside = project.join("pak").join("x.zip");
        assert!(matches!(
            build(&project, &inside, false),
            Err(ForgeError::InsideProject)
        ));
    }
    assert_eq!(packages[0], packages[1]);

    let mut library = Library::open(&folder.path().join("library")).unwrap();
    let package = folder.path().join("one.zip");
    let imported = library.import(&package, kh3::NAMES).unwrap();
    assert_eq!(imported.len(), 1);
    assert_eq!(imported[0].name, "Espada dorada");
    assert!(imported[0].enabled);
    let mods = library.catalog.mods().unwrap();
    assert_eq!(mods[0].versions[0].file_count, 4);
    assert!(mods[0].versions[0].for_this_game);
}

#[test]
fn every_template_starts_well_and_can_be_tried() {
    let folder = tempdir().unwrap();
    for language in [Language::Spanish, Language::English] {
        for template in Template::ALL {
            let name = format!("{}-{}", template.name(), language.code());
            let project = folder.path().join(&name);
            create(&project, template, &draft("autora.mod"), language).unwrap();
            assert!(matches!(
                create(&project, template, &draft("autora.mod"), language),
                Err(ForgeError::NotEmpty)
            ));
            let report = check(&project).unwrap();
            // The library of a C++ mod has to be compiled first.
            let ready = template != Template::Native;
            assert_eq!(report.has_errors(), !ready, "{:?}", report.diagnostics);
            if !ready {
                assert!(matches!(
                    prepare(&project),
                    Err(ForgeError::HasErrors { .. })
                ));
                continue;
            }
            let place = folder.path().join(format!("game {name}"));
            let rehearsal = rehearse(&project, Some(&place)).unwrap();
            assert_eq!(rehearsal.files.len(), 1);
            assert!(place.join(&rehearsal.files[0].0).is_file());
            let needs_loader = matches!(rehearsal.problems[..], [Problem::NeedsLoader { .. }]);
            assert_eq!(needs_loader, template == Template::Lua);
            assert!(matches!(
                rehearse(&project, Some(&place)),
                Err(ForgeError::NotEmpty)
            ));
        }
    }
}

#[test]
fn what_would_not_work_is_explained_with_its_path() {
    const COOKED: u32 = 0x8000_0000;
    let folder = tempdir().unwrap();
    let root = folder.path();
    let tail = 0x9E2A_83C1u32.to_le_bytes();
    put(
        root,
        "gummihub.json",
        br#"{"schema":1,"id":"A b","name":"x"}"#,
    );
    put(root, &format!("{GAME}/raw.uasset"), &asset(513, 0, b"x"));
    put(
        root,
        &format!("{GAME}/new.uasset"),
        &asset(518, COOKED, b"x"),
    );
    put(root, &format!("{GAME}/half.uasset"), &asset(0, COOKED, b""));
    put(root, &format!("{GAME}/fine.umap"), &asset(514, COOKED, b""));
    put(root, &format!("{GAME}/fine.uexp"), &tail);
    put(root, &format!("{GAME}/cut.uasset"), &asset(0, COOKED, b""));
    put(root, &format!("{GAME}/cut.uexp"), b"cut");
    put(root, &format!("{GAME}/photo.uasset"), b"PNG");
    put(root, &format!("{GAME}/alone.uexp"), &tail);
    put(root, &format!("{GAME}/ModActor.uasset"), b"");
    put(root, "pak/TresGame/Content/x.uasset", b"");
    put(root, "old.pak", b"not a pak");
    put(root, "code/Scripts/main.lua", b"\xEF\xBB\xBFprint(1)");
    put(root, "code/enabled.txt", b"");
    put(root, "code/dlls/other.dll", b"");
    put(root, "art/sword.blend", b"");
    put(root, ".git/config", b"");

    let game = GAME.replace('/', "\\");
    let field = |field, detail: &str| {
        let detail = detail.to_owned();
        Finding::Manifest(ManifestError::Field { field, detail })
    };
    let at = |path: &str| vec![format!("{game}\\{path}")];
    let one = |path: &str| vec![path.to_owned()];
    let expected = vec![
        (field(ManifestField::Id, "\"A b\""), one("gummihub.json")),
        (
            field(ManifestField::Version, "it is missing"),
            one("gummihub.json"),
        ),
        (Finding::NoHeader, at("alone.uexp")),
        (Finding::NoBody, at("half.uasset")),
        (Finding::Blueprint, at("ModActor.uasset")),
        (Finding::NotAnAsset, at("photo.uasset")),
        (Finding::NotCooked, at("raw.uasset")),
        (Finding::OutsideGame, one(r"pak\TresGame\Content\x.uasset")),
        (Finding::BrokenPak, one("old.pak")),
        (Finding::NoEntryPoint, one(r"code\dlls\other.dll")),
        (Finding::ScriptEncoding, one(r"code\Scripts\main.lua")),
        (Finding::CutBody, at("cut.uexp")),
        (Finding::NewerAsset, at("new.uasset")),
        (Finding::ForcedStart, one(r"code\enabled.txt")),
        (Finding::NeedsLoader, vec![]),
        (Finding::NoDocuments, vec![]),
        (Finding::LeftOut, vec![".git".into(), "art".into()]),
    ];
    assert_eq!(found(root), expected);
    for (finding, _) in expected {
        for language in [Language::Spanish, Language::English] {
            let (problem, solution) = finding.explain(language);
            assert!(!problem.is_empty() && !solution.is_empty());
        }
    }
}

#[test]
fn libraries_are_looked_at_without_running_them() {
    let folder = tempdir().unwrap();
    let root = folder.path();
    create(
        root,
        Template::Native,
        &draft("autora.motor"),
        Language::English,
    )
    .unwrap();
    let library = |machine: u16, exports: &str| {
        let mut out = b"MZ".to_vec();
        out.resize(0x3C, 0);
        out.extend(0x40u32.to_le_bytes());
        out.extend(b"PE\0\0");
        out.extend(machine.to_le_bytes());
        out.extend(exports.as_bytes());
        out
    };
    let path = "code/dlls/main.dll";
    let shown = vec![r"code\dlls\main.dll".to_owned()];
    let both = "start_mod\0uninstall_mod\0";
    put(root, path, &library(0x14C, both));
    assert_eq!(found(root)[0], (Finding::NotALibrary, shown.clone()));
    put(root, path, &library(0x8664, "start_mod\0"));
    assert_eq!(found(root)[0], (Finding::NoExports, shown));
    put(root, path, &library(0x8664, both));
    assert!(!check(root).unwrap().has_errors());

    // The one of the loader is not part of a mod.
    put(root, "code/UE4SS.dll", b"");
    assert_eq!(found(root)[0].0, Finding::HasLoader);
}

#[test]
fn the_description_is_edited_without_losing_what_is_not_known() {
    let folder = tempdir().unwrap();
    let root = folder.path();
    assert_eq!(Draft::read(root).unwrap(), Draft::default());
    put(
        root,
        "gummihub.json",
        br#"{"version":"1.0","homepage":"x","schema":1,"id":"autora.espada"}"#,
    );
    let mut edited = Draft::read(root).unwrap();
    assert_eq!(edited.version, "1.0");
    let before = fs::read(root.join("gummihub.json")).unwrap();
    assert!(matches!(
        edited.save(root),
        Err(ForgeError::BadDraft(errors)) if errors.len() == 2
    ));
    assert_eq!(fs::read(root.join("gummihub.json")).unwrap(), before);

    edited.version = "1.0.0".into();
    edited.name = "Espada".into();
    edited.requires = BTreeMap::from([("autora.base".into(), "^2.0".into())]);
    edited.incompatible = BTreeSet::from(["otro.mod".into()]);
    edited.save(root).unwrap();
    assert_eq!(Draft::read(root).unwrap(), edited);
    let text = fs::read_to_string(root.join("gummihub.json")).unwrap();
    let expected = r#"{
  "schema": 1,
  "id": "autora.espada",
  "name": "Espada",
  "version": "1.0.0",
  "requires": {
    "autora.base": "^2.0"
  },
  "incompatible": [
    "otro.mod"
  ],
  "homepage": "x"
}
"#;
    assert_eq!(text, expected);
    assert_eq!(suggest_id("  ¡Espada ñandú 2! "), "espada-nandu-2");
}

#[test]
fn conflicts_with_other_packages_are_found() {
    let folder = tempdir().unwrap();
    let project = |name: &str, id: &str, file: &str| {
        let root = folder.path().join(name);
        create(&root, Template::Content, &draft(id), Language::Spanish).unwrap();
        put(&root, &format!("{GAME}/{file}"), b"x");
        root
    };
    let ours = project("ours", "autora.espada", "sword.bin");
    let same = project("same", "otro.espada", "Sword.bin");
    let apart = project("apart", "otro.mapa", "map.bin");
    let mut edited = Draft::read(&ours).unwrap();
    edited.incompatible.insert("otro.mapa".into());
    edited.requires.insert("autora.base".into(), "^1".into());
    edited.save(&ours).unwrap();

    let others = [same, apart];
    let clashes = conflicts(&ours, &others).unwrap().clashes;
    let shared = "kingdom hearts iii/content/sword.bin".to_owned();
    let overlap = ("Espada dorada".to_owned(), vec![shared]);
    assert_eq!(clashes.overlaps, [overlap]);
    assert!(matches!(
        &clashes.problems[..],
        [Problem::Requires { id, .. }, Problem::Incompatible { .. }] if id == "autora.base"
    ));

    // Another version of itself is not compared, and that is said.
    let same = conflicts(&ours, std::slice::from_ref(&ours)).unwrap();
    assert!(same.clashes.overlaps.is_empty());
    assert_eq!(same.repeated.len(), 1);

    // A mod by someone who does not use GummiForge has no description.
    let plain = folder.path().join("plain");
    let (package, _keep) = prepare(&others[0]).unwrap();
    let mut archive = zip::ZipArchive::new(fs::File::open(package).unwrap()).unwrap();
    archive.extract(&plain).unwrap();
    fs::remove_file(plain.join("gummihub.json")).unwrap();
    fs::rename(plain.join("otro.espada_P.pak"), plain.join("x_P.pak")).unwrap();
    assert_eq!(
        conflicts(&ours, &[plain]).unwrap().clashes.overlaps.len(),
        1
    );
    assert_eq!(Finding::NeedsLoader.severity(), Severity::Note);
}

#[test]
fn a_folder_of_the_author_is_always_a_project() {
    let folder = tempdir().unwrap();
    let project = folder.path().join("project");
    let lua = Template::Lua;
    create(&project, lua, &draft("autora.mod"), Language::Spanish).unwrap();
    put(&project, &format!("{GAME}/a.bin"), b"x");
    let output = folder.path().join("a.zip");
    build(&project, &output, false).unwrap();
    let extracted = folder.path().join("extracted");
    let mut archive = zip::ZipArchive::new(fs::File::open(&output).unwrap()).unwrap();
    archive.extract(&extracted).unwrap();

    // What is tried is what would be built, not everything there is.
    let again = folder.path().join("again.zip");
    build(&extracted, &again, false).unwrap();
    let tried = rehearse(&extracted, None).unwrap().files;
    assert_eq!(tried, rehearse(&again, None).unwrap().files);
    assert_eq!(tried.len(), 1);

    // To compare with it, it is the mod of someone else.
    let ours = folder.path().join("ours");
    create(&ours, lua, &draft("autora.otro"), Language::Spanish).unwrap();
    put(&ours, &format!("{GAME}/a.bin"), b"y");
    let compared = conflicts(&ours, &[extracted]).unwrap();
    assert_eq!(compared.clashes.overlaps.len(), 1);

    // Without its description, a project is not mistaken for a mod.
    fs::remove_file(project.join("gummihub.json")).unwrap();
    let refused = conflicts(&ours, std::slice::from_ref(&project));
    assert!(matches!(refused, Err(ForgeError::HasErrors { project: at, .. }) if at == project));
    let outside = rehearse(folder.path(), None);
    assert!(matches!(outside, Err(ForgeError::HasErrors { .. })));
}

#[test]
fn mods_that_bring_the_same_loader_can_be_compared() {
    let folder = tempdir().unwrap();
    let ours = folder.path().join("ours");
    let lua = Template::Lua;
    create(&ours, lua, &draft("autora.mod"), Language::Spanish).unwrap();
    let others = ["one", "two"].map(|name| {
        let root = folder.path().join(name);
        put(&root, "dwmapi.dll", b"proxy");
        put(&root, "ue4ss/UE4SS.dll", b"loader");
        put(&root, &format!("ue4ss/Mods/{name}/Scripts/main.lua"), b"");
        root
    });
    let compared = conflicts(&ours, &others).unwrap();
    assert_eq!(compared, gummi_forge::Comparison::default());
}

#[test]
fn nothing_is_written_inside_a_project() {
    let folder = tempdir().unwrap();
    let root = folder.path().join("project");
    create(
        &root,
        Template::Lua,
        &draft("autora.mod"),
        Language::Spanish,
    )
    .unwrap();
    let place = root.join("code").join("new").join("test");
    let refused = rehearse(&root, Some(&place));
    assert!(matches!(refused, Err(ForgeError::InsideProject)));
    assert!(!root.join("code").join("new").exists());

    // The same folder, as another computer sees it.
    let text = root.to_string_lossy().replacen(":\\", "$\\", 1);
    let shared = Path::new(r"\\localhost").join(text);
    if shared.is_dir() {
        let refused = build(&root, &shared.join("code").join("x.zip"), false);
        assert!(matches!(refused, Err(ForgeError::InsideProject)));
    }
}

#[test]
fn a_description_that_is_not_understood_is_not_replaced() {
    let folder = tempdir().unwrap();
    let root = folder.path();
    let filler = "[1],".repeat(12_000);
    let texts = [
        r#"{"schema":2,"id":"autora.mod","name":"x","version":"1.0.0"}"#.to_owned(),
        r#"{"schema":1,"requires":["autora.base"]}"#.to_owned(),
        r#"{"schema":1,"incompatible":["otro.mod",5]}"#.to_owned(),
        // It fits as it is, but not once it is written for people.
        format!(r#"{{"schema":1,"x":[{filler}1]}}"#),
    ];
    for text in texts {
        put(root, "gummihub.json", text.as_bytes());
        assert!(draft("autora.mod").save(root).is_err());
        assert_eq!(
            fs::read_to_string(root.join("gummihub.json")).unwrap(),
            text
        );
    }
    assert!(Draft::read(&root.join("missing")).is_err());
}
