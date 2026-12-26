//! Local persistence in SQLite.

mod catalog;
mod cloud;
mod content;
mod downloads;
mod journal;
mod windows_path;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub use catalog::{Catalog, CatalogError, KnownOrigin, NewVersion};
pub use cloud::CloudLink;
pub use content::{copy_new, fingerprint, holds, read_content, write_new};
pub use downloads::{
    Download, DownloadId, DownloadState, DownloadStore, Purpose, Request, Source, SourceId,
};
use gummi_core::{BuildId, Game, Language, Settings};
pub use journal::{Journal, Leftover, Operation, Step};
use rusqlite::{Connection, ErrorCode, OptionalExtension, Params, TransactionBehavior, params};

/// Applied in order; `user_version` counts how many have run. Only append to this list.
const MIGRATIONS: [&str; 3] = [
    "
    CREATE TABLE preference (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT;
    CREATE TABLE game_folder (game TEXT PRIMARY KEY, path_utf16le BLOB NOT NULL) STRICT;
",
    "
    CREATE TABLE library_folder (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        path_utf16le BLOB NOT NULL
    ) STRICT;
",
    "
    CREATE TABLE cloud_link (
        account TEXT NOT NULL,
        id TEXT NOT NULL,
        revision INTEGER,
        changed_at INTEGER NOT NULL,
        content BLOB NOT NULL,
        PRIMARY KEY (account, id)
    ) STRICT, WITHOUT ROWID;
",
];
/// Build of the game whose risks the user has accepted, although nobody has tested it.
const ACCEPTED_BUILD: &str = "accepted-build";
const LANGUAGE: &str = "language";
const INTERFACE: &str = "interface";
const BACKDROP: &str = "backdrop";
const COMMUNITY: &str = "community";
const RECALLS: &str = "recalls";

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("the data was saved by a newer GummiHub (format {found}, supported {supported})")]
    NewerFormat { found: u32, supported: u32 },
    #[error("a saved folder is not a valid path")]
    InvalidPath,
    #[error("the saved data contradicts itself")]
    Inconsistent,
}

impl StorageError {
    /// True when retrying cannot help and only a new file will. A locked file or a full
    /// disk is not a reason to discard anyone's settings.
    pub fn needs_new_file(&self) -> bool {
        match self {
            Self::NewerFormat { .. } | Self::InvalidPath | Self::Inconsistent => true,
            Self::Sqlite(error) => matches!(
                error.sqlite_error_code(),
                Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)
            ),
            Self::Io(_) => false,
        }
    }
}

pub struct SettingsStore {
    connection: Connection,
}

impl SettingsStore {
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        migrate(&mut connection, &MIGRATIONS)?;
        Ok(Self { connection })
    }

    pub fn load(&self) -> Result<Settings, StorageError> {
        let language = self
            .preference(LANGUAGE)?
            .and_then(|code| Language::from_code(&code))
            .unwrap_or_default();
        let accepted_build = self
            .preference(ACCEPTED_BUILD)?
            .and_then(|build| build.parse().ok())
            .and_then(BuildId::new);
        Ok(Settings {
            language,
            kh3_folder: self.folder(
                "SELECT path_utf16le FROM game_folder WHERE game = ?1",
                [Game::KingdomHearts3.id()],
            )?,
            library_folder: self.folder("SELECT path_utf16le FROM library_folder", [])?,
            accepted_build,
        })
    }

    fn preference(&self, key: &str) -> Result<Option<String>, StorageError> {
        let query = "SELECT value FROM preference WHERE key = ?1";
        Ok(self
            .connection
            .query_row(query, [key], |row| row.get(0))
            .optional()?)
    }

    fn folder(&self, query: &str, params: impl Params) -> Result<Option<PathBuf>, StorageError> {
        self.connection
            .query_row(query, params, |row| row.get::<_, Vec<u8>>(0))
            .optional()?
            .map(|bytes| windows_path::decode(&bytes).ok_or(StorageError::InvalidPath))
            .transpose()
    }

    fn set_preference(&self, key: &str, value: &str) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO preference (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [key, value],
        )?;
        Ok(())
    }

    pub fn accept_build(&self, build: BuildId) -> Result<(), StorageError> {
        self.set_preference(ACCEPTED_BUILD, &build.to_string())
    }

    pub fn set_library_folder(&self, folder: &Path) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO library_folder VALUES (1, ?1)
             ON CONFLICT (id) DO UPDATE SET path_utf16le = excluded.path_utf16le",
            [windows_path::encode(folder)],
        )?;
        Ok(())
    }

    pub fn set_language(&self, language: Language) -> Result<(), StorageError> {
        self.set_preference(LANGUAGE, language.code())
    }

    /// How the interface looks and behaves. Its format belongs to whoever draws it.
    pub fn interface(&self) -> Result<Option<String>, StorageError> {
        self.preference(INTERFACE)
    }

    pub fn set_interface(&self, value: &str) -> Result<(), StorageError> {
        self.set_preference(INTERFACE, value)
    }

    /// The picture that the user has chosen for the start page.
    pub fn backdrop(&self) -> Result<Option<String>, StorageError> {
        self.preference(BACKDROP)
    }

    pub fn set_backdrop(&self, picture: &str) -> Result<(), StorageError> {
        self.set_preference(BACKDROP, picture)
    }

    /// The community server that the user has chosen. Its format belongs to whoever connects.
    pub fn community(&self) -> Result<Option<String>, StorageError> {
        self.preference(COMMUNITY)
    }

    pub fn set_community(&self, value: Option<&str>) -> Result<(), StorageError> {
        match value {
            Some(value) => self.set_preference(COMMUNITY, value),
            None => {
                self.connection
                    .execute("DELETE FROM preference WHERE key = ?1", [COMMUNITY])?;
                Ok(())
            }
        }
    }

    /// The last list of harmful mods that the community gave, as whoever asked for it keeps it.
    pub fn recalls(&self) -> Result<Option<String>, StorageError> {
        self.preference(RECALLS)
    }

    pub fn set_recalls(&self, value: &str) -> Result<(), StorageError> {
        self.set_preference(RECALLS, value)
    }

    /// `None` returns the game to automatic detection.
    pub fn set_game_folder(&self, game: Game, folder: Option<&Path>) -> Result<(), StorageError> {
        match folder {
            Some(folder) => self.connection.execute(
                "INSERT INTO game_folder (game, path_utf16le) VALUES (?1, ?2)
                 ON CONFLICT (game) DO UPDATE SET path_utf16le = excluded.path_utf16le",
                params![game.id(), windows_path::encode(folder)],
            )?,
            None => self
                .connection
                .execute("DELETE FROM game_folder WHERE game = ?1", [game.id()])?,
        };
        Ok(())
    }
}

fn migrate(connection: &mut Connection, migrations: &[&str]) -> Result<(), StorageError> {
    let supported = migrations.len() as u32;
    // Immediate, so two instances starting at once cannot both run the same step.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let found: u32 = transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let pending = migrations
        .get(found as usize..)
        .ok_or(StorageError::NewerFormat { found, supported })?;
    if pending.is_empty() {
        return Ok(());
    }
    for step in pending {
        transaction.execute_batch(step)?;
    }
    transaction.pragma_update(None, "user_version", supported)?;
    Ok(transaction.commit()?)
}

/// Moves an unusable settings file aside, keeping it for diagnosis, and returns its new path.
pub fn set_aside(path: &Path) -> io::Result<PathBuf> {
    for attempt in 1u32.. {
        let target = path.with_extension(format!("damaged-{attempt}.db"));
        if !target.try_exists()? {
            fs::rename(path, &target)?;
            return Ok(target);
        }
    }
    Err(io::ErrorKind::AlreadyExists.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use tempfile::TempDir;

    #[test]
    fn settings_survive_reopening_even_with_unpaired_surrogates() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("nested").join("settings.db");
        let folder = PathBuf::from(OsString::from_wide(&[0x44, 0x3A, 0x5C, 0xD800, 0x61, 0xF1]));
        {
            let store = SettingsStore::open(&file).unwrap();
            assert_eq!(store.load().unwrap(), Settings::default());
            store.set_language(Language::English).unwrap();
            store
                .set_game_folder(Game::KingdomHearts3, Some(&folder))
                .unwrap();
            store.set_library_folder(&folder).unwrap();
            store.accept_build(BuildId::new(7).unwrap()).unwrap();
        }
        let store = SettingsStore::open(&file).unwrap();
        let expected = Settings {
            language: Language::English,
            kh3_folder: Some(folder.clone()),
            library_folder: Some(folder),
            accepted_build: BuildId::new(7),
        };
        assert_eq!(store.load().unwrap(), expected);

        store.set_game_folder(Game::KingdomHearts3, None).unwrap();
        assert_eq!(store.load().unwrap().kh3_folder, None);
    }

    #[test]
    fn unusable_files_are_reported_and_never_overwritten() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("settings.db");
        fs::write(&file, "this is not a database, just some text".repeat(50)).unwrap();
        let original = fs::read(&file).unwrap();
        assert!(SettingsStore::open(&file).err().unwrap().needs_new_file());
        assert_eq!(fs::read(&file).unwrap(), original);

        let moved = set_aside(&file).unwrap();
        assert_eq!(fs::read(moved).unwrap(), original);
        SettingsStore::open(&file).unwrap();

        Connection::open(&file)
            .unwrap()
            .pragma_update(None, "user_version", 99)
            .unwrap();
        assert!(matches!(
            SettingsStore::open(&file),
            Err(StorageError::NewerFormat { found: 99, .. })
        ));
    }
}
