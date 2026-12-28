use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use gummi_core::{
    BuildId, DownloadProgress, GameSession, PlatformRecord, SteamLibrary, SteamStatus,
};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

use crate::vdf::{Table, VdfError};

/// Steam's own files are a few kilobytes. Anything larger is not what we expect.
const MAX_METADATA_BYTES: u64 = 4 * 1024 * 1024;
const CLIENT: &str = "steam.exe";
/// Starting the client and signing in, if it remembers the account.
const WAKE_PATIENCE: Duration = Duration::from_secs(45);

#[derive(Debug, thiserror::Error)]
pub enum SteamFileError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("the file is larger than expected")]
    TooLarge,
    #[error("the file is not valid UTF-8")]
    NotUtf8,
    #[error("the file is malformed: {0}")]
    Malformed(#[from] VdfError),
    #[error("the field \"{0}\" is missing or invalid")]
    InvalidField(&'static str),
}

/// Finds the Steam client through the registry and confirms it is really there.
#[cfg(windows)]
pub fn locate_client() -> Option<PathBuf> {
    use windows_registry::{CURRENT_USER, LOCAL_MACHINE};

    [
        (CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        (
            LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Valve\Steam",
            "InstallPath",
        ),
    ]
    .into_iter()
    .filter_map(|(hive, key, value)| hive.open(key).ok()?.get_hstring(value).ok())
    // Steam writes this value with forward slashes; collecting components normalizes them.
    .map(|path| PathBuf::from(path.to_os_string()).components().collect())
    .find(|root: &PathBuf| root.join(CLIENT).is_file())
}

/// The number of the account that is in the client, or of the last one that was.
pub fn account(root: &Path) -> Option<u64> {
    active()
        .or_else(|| last_account(&read_table(&root.join("config").join("loginusers.vdf")).ok()?))
}

/// In the registry there is only the part that changes from one person to another.
#[cfg(windows)]
fn active() -> Option<u64> {
    let key = windows_registry::CURRENT_USER
        .open(r"Software\Valve\Steam\ActiveProcess")
        .ok()?;
    let number = key.get_u32("ActiveUser").ok()?;
    (number != 0).then(|| FIRST_ACCOUNT + u64::from(number))
}

const FIRST_ACCOUNT: u64 = 76_561_197_960_265_728;

fn last_account(file: &Table) -> Option<u64> {
    let mut users = file.table("users")?.tables();
    let (number, _) = users.find(|(_, user)| user.text("MostRecent") == Some("1"))?;
    number.parse().ok()
}

/// A picture of a game that the client keeps for its own library. Its place has changed with
/// the versions of Steam.
pub fn artwork(root: &Path, app_id: u32, name: &str) -> Option<PathBuf> {
    let cache = root.join("appcache").join("librarycache");
    let old = cache.join(format!("{app_id}_{name}"));
    if old.is_file() {
        return Some(old);
    }
    let folder = cache.join(app_id.to_string());
    let inside = |folder: &Path| -> Vec<PathBuf> {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        entries.map(|entry| entry.path()).collect()
    };
    let first = inside(&folder);
    let deeper = first.iter().filter(|path| path.is_dir());
    let deeper: Vec<_> = deeper.flat_map(|path| inside(path)).collect();
    let wanted = |path: &PathBuf| path.file_name().is_some_and(|known| known == name);
    let mut found = first.into_iter().chain(deeper);
    found.find(|path| path.is_file() && wanted(path))
}

/// Combines the running processes with the game Steam says it is running. The process is the
/// stronger signal, but it takes a while to appear after Steam accepts a launch.
/// `neighbours` are what else counts as the game, because it uses the same files.
pub fn session(app_id: u32, executable: &str, neighbours: &[&str]) -> GameSession {
    let Ok(mut system) = System::new() else {
        return GameSession::Unknown;
    };
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let names: Vec<_> = system
        .processes()
        .values()
        .filter_map(|process| process.name().to_str())
        .collect();
    interpret_session(&names, running_app(), app_id, executable, neighbours)
}

fn interpret_session(
    processes: &[&str],
    running_app: Option<u32>,
    app_id: u32,
    executable: &str,
    neighbours: &[&str],
) -> GameSession {
    let running = |name: &str| processes.iter().any(|p| p.eq_ignore_ascii_case(name));
    if processes.is_empty() {
        GameSession::Unknown
    } else if running(executable) || neighbours.iter().any(|name| running(name)) {
        GameSession::Running
    // Steam leaves the value behind when it crashes, so it only counts while Steam runs.
    } else if running_app == Some(app_id) && running(CLIENT) {
        GameSession::Starting
    } else {
        GameSession::Idle
    }
}

#[cfg(windows)]
fn running_app() -> Option<u32> {
    windows_registry::CURRENT_USER
        .open(r"Software\Valve\Steam")
        .ok()?
        .get_u32("RunningAppID")
        .ok()
}

/// Hands the launch to Steam and returns at once. Steam may still update, sync or ask
/// something before the game appears, and this process ends long before that.
pub fn launch(client_root: &Path, app_id: u32) -> io::Result<()> {
    const ELEVATION_REQUIRED: i32 = 740;
    let launched = Command::new(client_root.join(CLIENT))
        .args(["-applaunch", &app_id.to_string()])
        .spawn();
    match launched {
        // Steam is set to run as administrator. The shell can ask for permission.
        Err(error) if error.raw_os_error() == Some(ELEVATION_REQUIRED) => {
            Command::new("explorer.exe")
                .arg(format!("steam://rungameid/{app_id}"))
                .spawn()
                .map(drop)
        }
        launched => launched.map(drop),
    }
}

/// Starts a program of the game itself. It looks in its environment for the game that it is, and
/// without that it would ask Steam to open the game again, with the menu.
pub fn start(program: &Path, folder: &Path, app_id: u32) -> io::Result<()> {
    let app_id = app_id.to_string();
    Command::new(program)
        .current_dir(folder)
        .env("SteamAppId", &app_id)
        .env("SteamGameId", &app_id)
        .spawn()
        .map(drop)
}

/// Opens the client if it is closed and waits for someone to be signed in.
pub fn wake(root: &Path) -> bool {
    if !is_client_running() {
        let opened = Command::new(root.join(CLIENT)).arg("-silent").spawn();
        if opened.is_err() {
            return false;
        }
    }
    let started = Instant::now();
    while !(is_client_running() && active().is_some()) {
        if started.elapsed() > WAKE_PATIENCE {
            return false;
        }
        thread::sleep(Duration::from_millis(500));
    }
    true
}

fn is_client_running() -> bool {
    let Ok(mut system) = System::new() else {
        return false;
    };
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let mut names = system.processes().values().map(|process| process.name());
    names.any(|name| name.eq_ignore_ascii_case(CLIENT))
}

pub fn inspect_client(root: Option<&Path>) -> SteamStatus {
    let Some(root) = root else {
        return SteamStatus::NotFound;
    };
    let (mut paths, library_list_problem) =
        match read_table(&root.join("steamapps").join("libraryfolders.vdf")) {
            Ok(table) => match table.table("libraryfolders") {
                Some(folders) => (library_paths(folders), None),
                None => (
                    vec![],
                    Some(SteamFileError::InvalidField("libraryfolders").to_string()),
                ),
            },
            // A fresh Steam install has no list until the first library is used.
            Err(SteamFileError::Io(error)) if error.kind() == io::ErrorKind::NotFound => {
                (vec![], None)
            }
            Err(error) => (vec![], Some(error.to_string())),
        };
    // The registry stores the client path in lower case; the library list keeps the real one.
    let root = match paths.iter().find(|path| same_location(path, root)) {
        Some(listed) => listed.clone(),
        None => {
            paths.insert(0, root.to_owned());
            root.to_owned()
        }
    };
    SteamStatus::Found {
        root,
        libraries: paths
            .into_iter()
            .map(|path| SteamLibrary {
                available: path.join("steamapps").is_dir(),
                path,
            })
            .collect(),
        library_list_problem,
    }
}

fn library_paths(folders: &Table) -> Vec<PathBuf> {
    folders
        .tables()
        .filter_map(|(_, library)| library.text("path"))
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .collect()
}

pub(crate) fn same_location(a: &Path, b: &Path) -> bool {
    a == b || matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}

/// Contents of `appmanifest_<id>.acf`, Steam's record of one installed application.
#[derive(Debug)]
pub struct AppManifest {
    install_dir: String,
    record: PlatformRecord,
}

impl AppManifest {
    pub fn path(steamapps: &Path, app_id: u32) -> PathBuf {
        steamapps.join(format!("appmanifest_{app_id}.acf"))
    }

    pub fn read(steamapps: &Path, app_id: u32) -> Result<Option<Self>, SteamFileError> {
        match read_table(&Self::path(steamapps, app_id)) {
            Ok(table) => Self::from_table(&table, app_id).map(Some),
            Err(SteamFileError::Io(error)) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn from_table(table: &Table, app_id: u32) -> Result<Self, SteamFileError> {
        let app = table
            .table("AppState")
            .ok_or(SteamFileError::InvalidField("AppState"))?;
        if number(app, "appid") != Some(app_id.into()) {
            return Err(SteamFileError::InvalidField("appid"));
        }
        let install_dir = app
            .text("installdir")
            .filter(|name| is_plain_name(name))
            .ok_or(SteamFileError::InvalidField("installdir"))?
            .to_owned();
        let flags = number(app, "StateFlags").ok_or(SteamFileError::InvalidField("StateFlags"))?;
        Ok(Self {
            install_dir,
            record: interpret(flags, app),
        })
    }

    pub fn folder(&self, steamapps: &Path) -> PathBuf {
        steamapps.join("common").join(&self.install_dir)
    }

    pub fn describes(&self, folder_name: &str) -> bool {
        self.install_dir.to_lowercase() == folder_name.to_lowercase()
    }

    pub fn into_record(self) -> PlatformRecord {
        self.record
    }
}

/// Bits of `StateFlags`. Valve does not document them; these values come from community
/// references and match the manifests seen on real machines (see docs/kh3-steam.md).
mod flag {
    pub const UNINSTALLED: u64 = 1;
    pub const UPDATE_REQUIRED: u64 = 1 << 1;
    pub const FULLY_INSTALLED: u64 = 1 << 2;
    pub const FILES_MISSING: u64 = 1 << 5;
    pub const FILES_CORRUPT: u64 = 1 << 7;
    pub const UPDATE_RUNNING: u64 = 1 << 8;
    pub const UPDATE_PAUSED: u64 = 1 << 9;
    pub const UPDATE_STARTED: u64 = 1 << 10;
    pub const UNINSTALLING: u64 = 1 << 11;
    /// Reconfiguring, validating, adding files, preallocating, downloading, staging,
    /// committing and stopping an update.
    pub const FILE_WORK: u64 = 0xFF << 16;
}

fn interpret(flags: u64, app: &Table) -> PlatformRecord {
    let has = |mask: u64| flags & mask != 0;
    let installed = number(app, "buildid").and_then(BuildId::new);
    let target = number(app, "TargetBuildID").and_then(BuildId::new);

    if has(flag::UNINSTALLED | flag::UNINSTALLING) {
        PlatformRecord::Uninstalled
    } else if !has(flag::FULLY_INSTALLED) {
        PlatformRecord::Downloading(download_progress(app))
    } else if has(flag::UPDATE_REQUIRED
        | flag::UPDATE_RUNNING
        | flag::UPDATE_PAUSED
        | flag::UPDATE_STARTED
        | flag::FILE_WORK)
        || (target.is_some() && target != installed)
    {
        PlatformRecord::UpdatePending {
            installed,
            target,
            // The manifest often keeps only UPDATE_STARTED while Steam is working.
            in_progress: has(flag::UPDATE_RUNNING | flag::UPDATE_STARTED | flag::FILE_WORK),
        }
    } else if has(flag::FILES_MISSING | flag::FILES_CORRUPT) {
        PlatformRecord::Damaged
    } else {
        PlatformRecord::Installed(installed)
    }
}

fn download_progress(app: &Table) -> Option<DownloadProgress> {
    let total = number(app, "BytesToDownload").filter(|total| *total > 0)?;
    // Steam leaves this at zero for most of a download, so zero means "unknown".
    let downloaded = number(app, "BytesDownloaded")
        .filter(|downloaded| *downloaded > 0)
        .map(|downloaded| downloaded.min(total));
    Some(DownloadProgress { downloaded, total })
}

fn number(table: &Table, key: &str) -> Option<u64> {
    table.text(key)?.parse().ok()
}

/// The manifest is external data: its folder name must not lead anywhere else.
fn is_plain_name(name: &str) -> bool {
    let mut components = Path::new(name).components();
    matches!(components.next(), Some(Component::Normal(first)) if first == name)
        && components.next().is_none()
        && !name.contains(':')
}

fn read_table(path: &Path) -> Result<Table, SteamFileError> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_METADATA_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_METADATA_BYTES {
        return Err(SteamFileError::TooLarge);
    }
    let text = String::from_utf8(bytes).map_err(|_| SteamFileError::NotUtf8)?;
    Ok(Table::parse(&text)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_account_is_known_without_opening_steam() {
        let users = r#""users" {
            "76561197960265729" { "AccountName" "one" "MostRecent" "0" }
            "76561197960265730" { "AccountName" "two" "MostRecent" "1" }
        }"#;
        let read = |text| last_account(&Table::parse(text).unwrap());
        assert_eq!(read(users), Some(76_561_197_960_265_730));
        assert_eq!(read(r#""users" { }"#), None);
    }

    #[test]
    fn a_session_needs_live_evidence() {
        let session = |processes: &[&str], app| {
            interpret_session(processes, app, 7, "Game.exe", &["Other.exe"])
        };
        assert_eq!(session(&[], Some(7)), GameSession::Unknown);
        assert_eq!(session(&["steam.exe"], Some(0)), GameSession::Idle);
        assert_eq!(session(&["other.EXE"], None), GameSession::Running);
        assert_eq!(session(&["steam.exe"], Some(8)), GameSession::Idle);
        assert_eq!(session(&["steam.exe"], Some(7)), GameSession::Starting);
        assert_eq!(session(&["explorer.exe"], Some(7)), GameSession::Idle);
        assert_eq!(session(&["GAME.EXE"], None), GameSession::Running);
    }
}
