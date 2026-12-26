//! Every scenario runs in temporary folders with synthetic files.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use gummi_core::{Blocker, ConflictKind, DesiredFile, Plan, RelativePath, Resolution};
use tempfile::TempDir;

use crate::{DeployError, Deployment, FOLDER, Recovery, Request, Status, fingerprint, status};

const CRASH_AT: &str = "GUMMIHUB_TEST_CRASH_AT";
const SCENARIO: &str = "GUMMIHUB_TEST_SCENARIO";
const CRASH_CODE: i32 = 86;

/// Ends the process without unwinding, like a power cut would, at the chosen point.
pub fn checkpoint() {
    static REACHED: AtomicUsize = AtomicUsize::new(1);
    let crash_at = env::var(CRASH_AT).ok().and_then(|at| at.parse().ok());
    if crash_at == Some(REACHED.fetch_add(1, Ordering::SeqCst)) {
        std::process::exit(CRASH_CODE);
    }
}

type Tree = BTreeMap<String, String>;

struct World {
    dir: TempDir,
}

impl World {
    /// A game with two files of its own and one mod installed by hand.
    fn new() -> Self {
        let world = Self {
            dir: TempDir::new().unwrap(),
        };
        for (path, text) in [
            ("game.exe", "game"),
            ("Paks/base.pak", "original base"),
            ("Paks/extra.pak", "original extra"),
            ("Paks/by-hand.pak", "external mod"),
        ] {
            write(&world.game().join(path), text);
        }
        world
    }

    fn game(&self) -> PathBuf {
        self.dir.path().join("game ñ")
    }

    /// Everything in the game except GummiHub's own folder. Folders end in a slash.
    fn tree(&self) -> Tree {
        let mut tree = Tree::new();
        let mut pending = vec![self.game()];
        while let Some(folder) = pending.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                let name = path.strip_prefix(self.game()).unwrap();
                let name = name.to_str().unwrap().replace('\\', "/");
                if name == FOLDER {
                    continue;
                }
                if path.is_dir() {
                    tree.insert(name + "/", String::new());
                    pending.push(path);
                } else {
                    tree.insert(name, fs::read_to_string(path).unwrap());
                }
            }
        }
        tree
    }

    fn preserved(&self) -> Vec<String> {
        fs::read_dir(self.game().join(FOLDER).join("preserved"))
            .unwrap()
            .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
            .collect()
    }

    fn deploy(&self, files: &[(&str, &str)]) -> Result<Plan, DeployError> {
        self.deploy_resolving(files, &[])
    }

    fn deploy_resolving(
        &self,
        files: &[(&str, &str)],
        resolutions: &[(&str, Resolution)],
    ) -> Result<Plan, DeployError> {
        deploy(self.dir.path(), &self.game(), files, resolutions)
    }

    fn recover(&self, keep_external: bool) -> Recovery {
        Deployment::open(&self.game())
            .unwrap()
            .recover(keep_external, &|| Ok(()))
            .unwrap()
    }

    /// Runs `scenario` in another process that dies at a checkpoint. False if it finished.
    fn crash(&self, scenario: &str, at: usize) -> bool {
        let output = Command::new(env::current_exe().unwrap())
            .args(["--exact", "tests::child_process", "--nocapture"])
            .env(SCENARIO, scenario)
            .env(CRASH_AT, at.to_string())
            .env("GUMMIHUB_TEST_WORLD", self.dir.path())
            .output()
            .unwrap();
        match output.status.code() {
            Some(CRASH_CODE) => true,
            Some(0) => false,
            code => panic!(
                "child ended with {code:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            ),
        }
    }
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

fn deploy(
    library: &Path,
    game: &Path,
    files: &[(&str, &str)],
    resolutions: &[(&str, Resolution)],
) -> Result<Plan, DeployError> {
    let desired: Vec<_> = files
        .iter()
        .map(|(target, text)| {
            let source = library.join("library").join(text);
            write(&source, text);
            DesiredFile {
                path: path(target),
                content: fingerprint(&source).unwrap(),
                source,
            }
        })
        .collect();
    let resolutions = resolutions
        .iter()
        .map(|(target, resolution)| (path(target), *resolution))
        .collect();
    let request = Request {
        files: &desired,
        allowed: &[path("Paks")],
        resolutions: &resolutions,
    };
    let mut deployment = Deployment::open(game)?;
    let plan = deployment.plan(&request)?;
    deployment.apply(&request, &plan, &|| Ok(()))?;
    Ok(plan)
}

/// Replaces a game file, replaces another one and adds a file in a new folder.
const FIRST: &[(&str, &str)] = &[
    ("Paks/base.pak", "mod base 1"),
    ("Paks/extra.pak", "mod extra"),
    ("Paks/~mods/a.pak", "mod a 1"),
    ("Paks/~mods/old/b.pak", "mod b"),
];
/// From `FIRST`: every kind of change, including replacing a file GummiHub did not manage.
const SECOND: &[(&str, &str)] = &[
    ("Paks/base.pak", "mod base 2"),
    ("Paks/~mods/a.pak", "mod a 2"),
    ("Paks/~mods/new/c.pak", "mod c"),
    ("Paks/by-hand.pak", "mod by hand"),
];

#[test]
fn child_process() {
    let Ok(scenario) = env::var(SCENARIO) else {
        return;
    };
    let world = PathBuf::from(env::var_os("GUMMIHUB_TEST_WORLD").unwrap());
    let game = world.join("game ñ");
    match scenario.as_str() {
        "second" => {
            deploy(&world, &game, SECOND, &[]).unwrap();
        }
        "recover" => {
            let mut deployment = Deployment::open(&game).unwrap();
            deployment.recover(false, &|| Ok(())).unwrap();
        }
        other => panic!("unknown scenario {other}"),
    }
}

#[test]
fn alternates_between_profiles_and_vanilla_without_losing_anything() {
    let world = World::new();
    let vanilla = world.tree();
    assert_eq!(status(&world.game()).unwrap(), Status::Clean);
    assert!(!world.game().join(FOLDER).exists(), "status left traces");

    for _ in 0..2 {
        world.deploy(FIRST).unwrap();
        let first = world.tree();
        assert_eq!(first["Paks/base.pak"], "mod base 1");
        assert_eq!(first["Paks/~mods/old/b.pak"], "mod b");
        assert_eq!(first["Paks/by-hand.pak"], "external mod");

        world.deploy(SECOND).unwrap();
        let second = world.tree();
        assert_eq!(second["Paks/base.pak"], "mod base 2");
        assert_eq!(second["Paks/extra.pak"], "original extra");
        assert_eq!(second["Paks/~mods/new/c.pak"], "mod c");
        assert!(!second.contains_key("Paks/~mods/old/"));

        world.deploy(&[]).unwrap();
        assert_eq!(world.tree(), vanilla);
    }
    assert!(world.preserved().is_empty());
    for folder in ["backup", "staging"] {
        let folder = world.game().join(FOLDER).join(folder);
        assert_eq!(fs::read_dir(folder).unwrap().count(), 0);
    }
}

#[test]
fn a_process_killed_at_any_point_leaves_a_recoverable_installation() {
    const THREADS: usize = 6;
    let interrupted: usize = std::thread::scope(|scope| {
        let threads: Vec<_> = (1..=THREADS)
            .map(|first| scope.spawn(move || kill_every(first, THREADS)))
            .collect();
        threads.into_iter().map(|t| t.join().unwrap()).sum()
    });
    // Eleven changes on disk, plus the instants after announcing and before committing.
    assert!(interrupted >= 13, "only {interrupted} interruptions");
}

/// Kills the process at `first`, then every `step` checkpoints, until it finishes unharmed.
fn kill_every(first: usize, step: usize) -> usize {
    let mut interrupted = 0;
    for at in (first..).step_by(step) {
        let world = World::new();
        let vanilla = world.tree();
        world.deploy(FIRST).unwrap();
        let before = world.tree();
        if !world.crash("second", at) {
            break;
        }
        if status(&world.game()).unwrap() == Status::Interrupted {
            interrupted += 1;
            assert!(matches!(
                world.deploy(SECOND),
                Err(DeployError::RecoveryRequired)
            ));
            // The recovery itself is killed over and over, a little later each time.
            for again in 1.. {
                if !world.crash("recover", again) {
                    break;
                }
            }
            assert_eq!(world.tree(), before, "killed at {at}");
        }
        assert_eq!(status(&world.game()).unwrap(), Status::Clean);
        world.deploy(SECOND).unwrap();
        assert_eq!(world.tree()["Paks/~mods/new/c.pak"], "mod c");
        world.deploy(&[]).unwrap();
        assert_eq!(world.tree(), vanilla, "killed at {at}");
        assert!(world.preserved().is_empty(), "killed at {at}");
    }
    interrupted
}

#[test]
fn external_changes_are_kept_until_the_user_decides() {
    let world = World::new();
    world.deploy(FIRST).unwrap();
    write(&world.game().join("Paks/base.pak"), "steam update");
    write(&world.game().join("Paks/~mods/a.pak"), "edited by hand");
    let edited = world.tree();

    assert!(matches!(world.deploy(&[]), Err(DeployError::Conflicts)));
    assert_eq!(world.tree(), edited);

    world
        .deploy_resolving(
            &[],
            &[
                ("Paks/base.pak", Resolution::KeepExternal),
                ("Paks/~mods/a.pak", Resolution::Proceed),
            ],
        )
        .unwrap();
    let tree = world.tree();
    assert_eq!(tree["Paks/base.pak"], "steam update");
    assert_eq!(tree["Paks/extra.pak"], "original extra");
    assert!(!tree.contains_key("Paks/~mods/"));
    let mut preserved = world.preserved();
    preserved.sort();
    assert_eq!(preserved, ["edited by hand", "original base"]);
}

#[test]
fn what_the_user_agreed_to_replace_never_returns() {
    let world = World::new();
    let vanilla = world.tree();
    let mods = [("Paks/~mods/a.pak", "a"), ("Paks/~mods/b.pak", "b")];
    world.deploy(&mods[..1]).unwrap();
    write(&world.game().join("Paks/~mods/a.pak"), "altered");
    write(&world.game().join("Paks/~mods/b.pak"), "stranger");
    let proceed = mods.map(|(file, _)| (file, Resolution::Proceed));
    world.deploy_resolving(&mods, &proceed).unwrap();
    world.deploy(&[]).unwrap();
    assert_eq!(world.tree(), vanilla);
    let mut preserved = world.preserved();
    preserved.sort();
    assert_eq!(preserved, ["altered", "stranger"]);
}

#[test]
fn a_repaired_original_is_recognised_and_an_unusable_backup_is_reported() {
    let world = World::new();
    let vanilla = world.tree();
    world.deploy(FIRST).unwrap();
    write(&world.game().join("Paks/base.pak"), "original base");
    world.deploy(&[]).unwrap();
    assert_eq!(world.tree(), vanilla);

    world.deploy(&[("Paks/base.pak", "mod base 1")]).unwrap();
    let backup = world.game().join(FOLDER).join("backup");
    let backup = fs::read_dir(backup)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let request = Request {
        files: &[],
        allowed: &[],
        resolutions: &BTreeMap::new(),
    };
    fs::write(&backup, "damaged").unwrap();
    for _ in 0..2 {
        let deployment = Deployment::open(&world.game()).unwrap();
        let plan = deployment.plan(&request).unwrap();
        assert_eq!(plan.conflicts[0].kind, ConflictKind::BackupMissing);
        let _ = fs::remove_file(&backup);
    }
}

#[test]
fn a_failure_halfway_undoes_what_was_done() {
    use std::os::windows::fs::OpenOptionsExt;

    let world = World::new();
    world.deploy(FIRST).unwrap();
    let before = world.tree();
    {
        // Readable but impossible to move, like a file another program has open.
        let _held = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(world.game().join("Paks/~mods/a.pak"))
            .unwrap();
        let result = world.deploy(SECOND);
        assert!(matches!(result, Err(DeployError::Io { .. })), "{result:?}");
        assert_eq!(world.tree(), before);
    }
    assert_eq!(status(&world.game()).unwrap(), Status::Clean);
    world.deploy(SECOND).unwrap();
}

#[test]
fn recovery_does_not_overwrite_files_that_appeared_meanwhile() {
    let world = World::new();
    world.deploy(FIRST).unwrap();
    let target = world.game().join("Paks/base.pak");
    // Stops when the managed file has just been set aside and its place is empty.
    let at = (1..)
        .find(|at| {
            let probe = World::new();
            probe.deploy(FIRST).unwrap();
            assert!(probe.crash("second", *at));
            !probe.game().join("Paks/base.pak").exists()
        })
        .unwrap();
    assert!(world.crash("second", at));
    write(&target, "stranger");

    let conflicts = Recovery::Conflicts(vec![path("Paks/base.pak")]);
    assert_eq!(world.recover(false), conflicts);
    assert_eq!(status(&world.game()).unwrap(), Status::Interrupted);
    assert_eq!(world.recover(true), Recovery::Restored);
    assert_eq!(fs::read_to_string(target).unwrap(), "stranger");
    assert_eq!(world.tree()["Paks/~mods/a.pak"], "mod a 1");
    assert_eq!(world.preserved(), ["mod base 1"]);
}

#[test]
fn recovery_recreates_folders_and_notices_late_changes() {
    // Every point at which the user could find the folder half changed and delete it.
    let mut recreated = 0;
    for at in 14.. {
        let world = World::new();
        world.deploy(FIRST).unwrap();
        if !world.crash("second", at) {
            break;
        }
        if status(&world.game()).unwrap() == Status::Interrupted {
            fs::remove_dir_all(world.game().join("Paks/~mods")).unwrap();
            assert_eq!(world.recover(true), Recovery::Restored, "killed at {at}");
            assert_eq!(world.tree()["Paks/base.pak"], "mod base 1");
            assert_eq!(world.tree()["Paks/by-hand.pak"], "external mod");
            recreated += usize::from(world.tree().contains_key("Paks/~mods/a.pak"));
        }
    }
    assert!(recreated > 0);

    // Someone writes over a deployed file between the examination and the first move.
    let world = World::new();
    world.deploy(FIRST).unwrap();
    let at = (1..)
        .find(|at| {
            let probe = World::new();
            probe.deploy(FIRST).unwrap();
            assert!(probe.crash("second", *at));
            probe.tree().get("Paks/by-hand.pak").map(String::as_str) == Some("mod by hand")
        })
        .unwrap();
    assert!(world.crash("second", at));
    let target = world.game().join("Paks/by-hand.pak");
    let calls = AtomicUsize::new(0);
    let ready = || {
        if calls.fetch_add(1, Ordering::SeqCst) == 1 {
            write(&target, "late edit");
        }
        Ok(())
    };
    let mut deployment = Deployment::open(&world.game()).unwrap();
    let conflicts = Recovery::Conflicts(vec![path("Paks/by-hand.pak")]);
    assert_eq!(deployment.recover(false, &ready).unwrap(), conflicts);
    assert_eq!(
        deployment.recover(true, &ready).unwrap(),
        Recovery::Restored
    );
    assert_eq!(fs::read_to_string(&target).unwrap(), "late edit");
    assert_eq!(world.preserved(), ["external mod"]);
    assert_eq!(world.tree()["Paks/base.pak"], "mod base 1");
}

#[test]
fn a_link_that_replaced_a_created_folder_is_left_alone() {
    let world = World::new();
    world.deploy(&[("Paks/~mods/a.pak", "mod a")]).unwrap();
    let mods = world.game().join("Paks/~mods");
    write(&mods.join("mine.pak"), "mine");
    world.deploy(&[]).unwrap();
    let elsewhere = world.dir.path().join("elsewhere");
    fs::rename(&mods, &elsewhere).unwrap();
    junction(&mods, &elsewhere);

    world.deploy(&[("Paks/base.pak", "mod base")]).unwrap();
    assert_eq!(fs::read_to_string(mods.join("mine.pak")).unwrap(), "mine");
}

#[test]
fn content_put_by_hand_never_becomes_the_original() {
    let world = World::new();
    let vanilla = world.tree();
    let v1 = [("Paks/base.pak", "v1"), ("Paks/~mods/a.pak", "a1")];
    let v2 = [("Paks/base.pak", "v2"), ("Paks/~mods/a.pak", "a2")];
    world.deploy(&v1).unwrap();
    for (file, text) in v2 {
        write(&world.game().join(file), text);
    }
    world.deploy(&v2).unwrap();
    world.deploy(&[]).unwrap();
    assert_eq!(world.tree(), vanilla);

    // The original comes back, as Steam's file check does, and the mod is deployed again.
    world.deploy(&v1).unwrap();
    write(&world.game().join("Paks/base.pak"), "original base");
    world
        .deploy_resolving(&v1, &[("Paks/base.pak", Resolution::Proceed)])
        .unwrap();
    assert!(world.preserved().is_empty());
    world.deploy(&[]).unwrap();
    assert_eq!(world.tree(), vanilla);
}

fn junction(link: &Path, target: &Path) {
    let made = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([link.as_os_str(), target.as_os_str()])
        .output()
        .unwrap();
    assert!(made.status.success());
}

#[test]
fn refuses_unsafe_or_stale_requests() {
    let world = World::new();
    let outside = world.dir.path().join("outside");
    fs::create_dir(&outside).unwrap();
    junction(&world.game().join("Paks/link"), &outside);

    let not_allowed = |file| {
        matches!(
            world.deploy(&[(file, "x")]),
            Err(DeployError::NotAllowed(_))
        )
    };
    assert!(not_allowed("game.exe"));
    assert!(not_allowed(".gummihub/deployment.db"));
    assert!(matches!(
        world.deploy(&[("Paks/link/x.pak", "x")]),
        Err(DeployError::Conflicts)
    ));
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);

    let source = world.dir.path().join("library/changing");
    write(&source, "promised");
    let desired = [DesiredFile {
        path: path("Paks/new.pak"),
        content: fingerprint(&source).unwrap(),
        source: source.clone(),
    }];
    let allowed = [path("Paks")];
    let request = Request {
        files: &desired,
        allowed: &allowed,
        resolutions: &BTreeMap::new(),
    };
    let mut deployment = Deployment::open(&world.game()).unwrap();
    let plan = deployment.plan(&request).unwrap();
    assert!(matches!(
        Deployment::open(&world.game()),
        Err(DeployError::Busy)
    ));
    let calls = AtomicUsize::new(0);
    let game_started = || match calls.fetch_add(1, Ordering::SeqCst) {
        0 => Ok(()),
        _ => Err(Blocker::GameActive),
    };
    assert!(matches!(
        deployment.apply(&request, &plan, &game_started),
        Err(DeployError::Blocked(Blocker::GameActive))
    ));
    let staging = world.game().join(FOLDER).join("staging");
    assert_eq!(fs::read_dir(staging).unwrap().count(), 0);
    write(&source, "tampered");
    assert!(matches!(
        deployment.apply(&request, &plan, &|| Ok(())),
        Err(DeployError::WrongContent(_))
    ));
    write(&world.game().join("Paks/new.pak"), "arrived later");
    assert!(matches!(
        deployment.apply(&request, &plan, &|| Ok(())),
        Err(DeployError::PlanChanged)
    ));
}
