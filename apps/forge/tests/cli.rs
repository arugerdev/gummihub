#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use gummi_core::Game;
use gummi_forge::{build, check, file_name};
use gummi_library::Library;
use gummi_storage::SettingsStore;
use tempfile::tempdir;

fn run(folder: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gummiforge"))
        .args(arguments)
        .current_dir(folder)
        .env("GUMMIHUB_DATA_DIR", folder.join("data"))
        .output()
        .unwrap()
}

fn done(folder: &Path, arguments: &[&str]) -> String {
    let output = run(folder, arguments);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success(), "{arguments:?}: {text}");
    text
}

/// An author can do everything without the interface, and what they get is the same.
#[test]
fn a_mod_is_created_checked_packed_and_installed() {
    let folder = tempdir().unwrap();
    let root = folder.path();
    let id = "autora.menus";
    let options = ["--template", "lua", "--name", "Menús", "--id", id];
    done(root, &[&["new", "menus"], &options[..]].concat());
    done(root, &["describe", "menus", "--requires", "otra.base@^1.0"]);
    let text = done(root, &["describe", "menus", "--forget", "otra.base"]);
    assert!(text.contains("Menús") && !text.contains("otra.base"));
    done(root, &["check", "menus", "--lang", "en"]);
    done(root, &["try", "menus", "--in", "test"]);
    let script = r"KINGDOM HEARTS III\Binaries\Win64\ue4ss\Mods\autora_menus\Scripts\main.lua";
    assert!(root.join("test").join(script).is_file());

    done(root, &["build", "menus"]);
    let package = root.join("autora.menus-1.0.0.zip");
    assert_eq!(run(root, &["build", "menus"]).status.code(), Some(1));
    done(root, &["build", "menus", "--force"]);
    done(root, &["build", "menus", "--force", "-o", "."]);

    // Without a library there is nowhere to put it, and none is started.
    assert_eq!(run(root, &["install", "menus"]).status.code(), Some(1));
    let data = root.join("data");
    assert!(!data.exists());
    SettingsStore::open(&data.join("settings.db")).unwrap();
    drop(Library::open(&data.join("library"), Game::KingdomHearts3).unwrap());
    let text = done(root, &["install", "menus"]);
    assert!(text.contains("aceptarlo"));
    done(root, &["install", "autora.menus-1.0.0.zip"]);

    // The interface uses these functions.
    let project = root.join("menus");
    let report = check(&project).unwrap();
    let other = root.join("other");
    fs::create_dir(&other).unwrap();
    let other = other.join(file_name(&report.manifest.unwrap()));
    build(&project, &other, false).unwrap();
    assert_eq!(fs::read(&package).unwrap(), fs::read(&other).unwrap());
    let mut library = Library::open(&data.join("library"), Game::KingdomHearts3).unwrap();
    library.import(&other).unwrap();
    let mods = library.catalog.mods().unwrap();
    assert_eq!(mods.len(), 1);
    assert_eq!(mods[0].versions.len(), 1);
}

#[test]
fn mistakes_have_their_own_exit_code() {
    let folder = tempdir().unwrap();
    let root = folder.path();
    for wrong in [
        &["biuld", "x"][..],
        &["build"],
        &["check", "x", "--lang", "fr"],
        &["new", "x", "--template", "blueprint"],
        &["describe", "x", "--requires", "base"],
        &["check", "x", "--nothing"],
        // They would be ignored.
        &["build", "x", "--version", "2.0.0"],
        &["try", "x", "-o", "y"],
        &["new", "x", "--requires", "a.b@1", "--requires", "a.b@2"],
    ] {
        assert_eq!(run(root, wrong).status.code(), Some(2), "{wrong:?}");
    }
    assert_eq!(run(root, &["check", "x"]).status.code(), Some(1));
    done(root, &["new", "motor", "--template", "cpp"]);
    assert_eq!(run(root, &["check", "motor"]).status.code(), Some(1));
    assert_eq!(run(root, &["new", "motor"]).status.code(), Some(1));
    assert_eq!(run(root, &["describe", "x"]).status.code(), Some(1));
    done(root, &["--help"]);
}
