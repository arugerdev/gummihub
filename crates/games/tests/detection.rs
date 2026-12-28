//! Runs the KH3 detector against synthetic Steam trees. No game files are involved.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};

use gummi_core::{
    BuildId, Content, InstallState, LocationSource, ModId, RelativePath, Role, Slot, SteamStatus,
    StoredFile, StoredPath,
};
use gummi_games::kh3::{
    STEAM, destination, external_paks, mod_at, unlisted_code, unrecognised_files,
};
use tempfile::TempDir;

const EXE: &str = r"KINGDOM HEARTS III\Binaries\Win64\KINGDOM HEARTS III.exe";
const PAK: &str = r"KINGDOM HEARTS III\Content\Paks\pakchunk0-WindowsNoEditor.pak";

/// A Steam client in `client` with one extra library in `library`.
struct FakeSteam {
    dir: TempDir,
}

impl FakeSteam {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let steam = Self { dir };
        for root in [steam.client(), steam.library()] {
            fs::create_dir_all(root.join("steamapps").join("common")).unwrap();
        }
        let escape = |path: PathBuf| path.to_str().unwrap().replace('\\', "\\\\");
        let list = format!(
            "\"libraryfolders\"\n{{\n\"0\" {{ \"path\" \"{}\" }}\n\"1\" {{ \"path\" \"{}\" }}\n\"2\" {{ \"path\" \"{}\" }}\n}}",
            escape(steam.client()),
            escape(steam.library()),
            escape(steam.dir.path().join("unplugged")),
        );
        fs::write(steam.client().join(r"steamapps\libraryfolders.vdf"), list).unwrap();
        steam
    }

    fn client(&self) -> PathBuf {
        self.dir.path().join("client")
    }

    fn library(&self) -> PathBuf {
        self.dir.path().join("library ñ")
    }

    fn game(&self) -> PathBuf {
        self.library().join(r"steamapps\common\KINGDOM HEARTS III")
    }

    fn write_manifest(&self, fields: &str) {
        fs::write(
            self.library().join(r"steamapps\appmanifest_2552450.acf"),
            format!(
                "\"AppState\"\n{{\n\"appid\" \"2552450\"\n\"installdir\" \"KINGDOM HEARTS III\"\n{fields}\n}}"
            ),
        )
        .unwrap();
    }

    fn write_game(&self) {
        write_game_files(&self.game());
    }

    fn state(&self) -> InstallState {
        STEAM.detect(Some(&self.client()), None).state
    }
}

fn write_game_files(folder: &Path) {
    for file in [EXE, PAK] {
        let path = folder.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "synthetic").unwrap();
    }
}

fn build(id: u64) -> Option<BuildId> {
    BuildId::new(id)
}

#[test]
fn explains_absence_without_steam_or_without_the_game() {
    let without_steam = STEAM.detect(None, None);
    assert_eq!(without_steam.steam, SteamStatus::NotFound);
    assert_eq!(without_steam.state, InstallState::NotFound);

    let steam = FakeSteam::new();
    fs::create_dir_all(steam.game()).unwrap();
    let detection = STEAM.detect(Some(&steam.client()), None);
    assert_eq!(detection.state, InstallState::NotFound);
    assert_eq!(detection.folder, None);
    let SteamStatus::Found { libraries, .. } = detection.steam else {
        panic!("Steam should be found");
    };
    let available: Vec<_> = libraries.iter().map(|library| library.available).collect();
    assert_eq!(available, [true, true, false]);
}

#[test]
fn an_existing_folder_is_not_an_installed_game() {
    // Same values Steam writes during a real first download.
    let steam = FakeSteam::new();
    fs::create_dir_all(steam.game()).unwrap();
    steam.write_manifest(
        "\"StateFlags\" \"1026\"\n\"buildid\" \"0\"\n\"TargetBuildID\" \"14790811\"\n\"BytesToDownload\" \"69929957088\"\n\"BytesDownloaded\" \"0\"",
    );
    for detection in [
        STEAM.detect(Some(&steam.client()), None),
        STEAM.detect(None, Some(&steam.game())),
    ] {
        let InstallState::Downloading(Some(progress)) = detection.state else {
            panic!("expected a download, got {:?}", detection.state);
        };
        assert_eq!(progress.total, 69_929_957_088);
        assert_eq!(progress.downloaded, None);
        assert_eq!(detection.folder, Some(steam.game()));
    }
}

#[test]
fn contrasts_the_manifest_with_the_files() {
    let steam = FakeSteam::new();
    steam.write_manifest("\"StateFlags\" \"4\"\n\"buildid\" \"10\"\n\"TargetBuildID\" \"10\"");
    assert_eq!(steam.state(), InstallState::Damaged { missing: vec![] });

    steam.write_game();
    assert_eq!(
        steam.state(),
        InstallState::UnverifiedVersion { build: build(10) }
    );

    fs::write(steam.game().join(PAK), "").unwrap();
    assert_eq!(
        steam.state(),
        InstallState::Damaged {
            missing: vec![PAK.into()]
        }
    );

    steam.write_manifest("\"StateFlags\" \"6\"\n\"buildid\" \"10\"\n\"TargetBuildID\" \"11\"");
    assert_eq!(
        steam.state(),
        InstallState::UpdatePending {
            installed: build(10),
            target: build(11),
            in_progress: false
        }
    );
    // What Steam keeps in the manifest while it downloads an update.
    steam.write_manifest("\"StateFlags\" \"1030\"\n\"buildid\" \"10\"\n\"TargetBuildID\" \"11\"");
    assert_eq!(
        steam.state(),
        InstallState::UpdatePending {
            installed: build(10),
            target: build(11),
            in_progress: true
        }
    );
    fs::remove_dir_all(steam.game()).unwrap();
    assert_eq!(steam.state(), InstallState::Damaged { missing: vec![] });
}

#[test]
fn rejects_manifests_that_cannot_be_trusted() {
    let steam = FakeSteam::new();
    steam.write_game();
    let manifest = steam.library().join(r"steamapps\appmanifest_2552450.acf");
    for content in [
        "\"AppState\" {",
        "\"AppState\" { \"appid\" \"1\" \"installdir\" \"x\" \"StateFlags\" \"4\" }",
        "\"AppState\" { \"appid\" \"2552450\" \"installdir\" \"..\\\\..\\\\x\" \"StateFlags\" \"4\" }",
        "\"AppState\" { \"appid\" \"2552450\" \"installdir\" \"C:\\\\x\" \"StateFlags\" \"4\" }",
    ] {
        fs::write(&manifest, content).unwrap();
        let state = steam.state();
        assert!(
            matches!(state, InstallState::Unreadable { .. }),
            "{content} gave {state:?}"
        );
    }
}

#[test]
fn validates_a_chosen_folder_on_its_own_merits() {
    let steam = FakeSteam::new();
    let elsewhere = steam.dir.path().join("elsewhere");
    let state = |folder: &Path| STEAM.detect(Some(&steam.client()), Some(folder)).state;

    assert_eq!(state(&elsewhere), InstallState::FolderMissing);
    fs::create_dir(&elsewhere).unwrap();
    assert_eq!(
        state(&elsewhere),
        InstallState::NotTheGame {
            missing: vec![EXE.into(), PAK.into()]
        }
    );
    write_game_files(&elsewhere);
    assert_eq!(state(&elsewhere), InstallState::UnknownToPlatform);

    let detection = STEAM.detect(Some(&steam.client()), Some(&elsewhere));
    assert_eq!(detection.source, LocationSource::Manual);
    assert_eq!(detection.folder, Some(elsewhere));
}

#[test]
fn a_damaged_library_list_still_checks_the_main_library() {
    let steam = FakeSteam::new();
    fs::write(
        steam.client().join(r"steamapps\libraryfolders.vdf"),
        "\"libraryfolders\" {",
    )
    .unwrap();
    write_game_files(&steam.client().join(r"steamapps\common\KINGDOM HEARTS III"));
    let detection = STEAM.detect(Some(&steam.client()), None);
    assert_eq!(detection.state, InstallState::UnknownToPlatform);
    assert!(matches!(
        detection.steam,
        SteamStatus::Found { library_list_problem: Some(_), libraries, .. } if libraries.len() == 1
    ));
}

#[test]
fn only_the_copy_steam_would_run_can_be_launched() {
    let steam = FakeSteam::new();
    steam.write_game();
    assert_eq!(
        STEAM.launcher(&STEAM.detect(Some(&steam.client()), None)),
        None
    );

    steam.write_manifest("\"StateFlags\" \"4\"\n\"buildid\" \"10\"");
    let detection = STEAM.detect(Some(&steam.client()), Some(&steam.game()));
    assert_eq!(STEAM.launcher(&detection), Some(steam.client().as_path()));
    assert_eq!(
        STEAM.launcher(&STEAM.detect(None, Some(&steam.game()))),
        None
    );

    // Complete and with a manifest, but in a library this Steam client does not know.
    let other = FakeSteam::new();
    other.write_game();
    other.write_manifest("\"StateFlags\" \"4\"\n\"buildid\" \"10\"");
    let detection = STEAM.detect(Some(&steam.client()), Some(&other.game()));
    assert_eq!(STEAM.launcher(&detection), None);
}

#[test]
fn tells_original_files_from_the_rest() {
    let steam = FakeSteam::new();
    steam.write_game();
    let paks = steam.game().join(PAK).parent().unwrap().to_owned();
    let binaries = steam.game().join(EXE).parent().unwrap().to_owned();
    for original in [
        paks.join("pakchunk1_s10-WindowsNoEditor_0_P.pak"),
        binaries.join("xinput1_3.dll"),
        binaries.join("api-ms-win-core-file-l1-1-0.dll"),
    ] {
        fs::write(original, "original").unwrap();
    }
    assert_eq!(
        unrecognised_files(&steam.game(), &[]).unwrap(),
        Vec::<PathBuf>::new()
    );

    fs::create_dir_all(paks.join("~mods/empty")).unwrap();
    fs::write(paks.join("~mods/pakchunk0-WindowsNoEditor.pak"), "mod").unwrap();
    let file = StoredFile {
        place: StoredPath {
            role: Role::Pak,
            path: RelativePath::parse("any.pak").unwrap(),
        },
        content: Content {
            size: 0,
            sha256: [0; 32],
        },
    };
    let own = destination(&Slot {
        rank: 12,
        mod_id: ModId(3),
        name: "Ñandú: the_mod (v2)!",
        file: &file,
        part: 0,
    })
    .unwrap();
    fs::create_dir(paks.join("~GummiHub")).unwrap();
    fs::write(own.under(&steam.game()), "ours").unwrap();
    assert_eq!(own.file_name(), "0012-and-the-mod-v2-3_P.pak");
    assert_eq!(mod_at(&own), Some(ModId(3)));
    fs::write(paks.join("pakchunk99-WindowsNoEditor.pak"), "mod").unwrap();
    fs::write(binaries.join("dwmapi.dll"), "loader").unwrap();
    let found = unrecognised_files(&steam.game(), &[own]).unwrap();
    let names: Vec<_> = found.iter().map(|path| path.file_name().unwrap()).collect();
    assert_eq!(
        names,
        [
            "dwmapi.dll",
            "pakchunk99-WindowsNoEditor.pak",
            "pakchunk0-WindowsNoEditor.pak"
        ]
    );
    let external = external_paks(&steam.game(), &found);
    assert_eq!(external.len(), 2);
}

#[test]
fn code_left_next_to_the_loader_is_noticed_before_it_can_start() {
    let steam = FakeSteam::new();
    steam.write_game();
    assert_eq!(
        unlisted_code(&steam.game(), &[]).unwrap(),
        Vec::<PathBuf>::new()
    );
    let mods = Path::new(r"KINGDOM HEARTS III\Binaries\Win64\ue4ss\Mods");
    for file in [
        r"Old\dlls\main.dll",
        r"Old\enabled.txt",
        r"Mine\Scripts\main.lua",
    ] {
        let file = steam.game().join(mods).join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "code").unwrap();
    }
    let mine = mods.join(r"Mine\Scripts\main.lua");
    let mine = RelativePath::parse(mine.to_str().unwrap()).unwrap();
    assert_eq!(
        unlisted_code(&steam.game(), &[mine]).unwrap(),
        [mods.join(r"Old\dlls\main.dll")]
    );
}
