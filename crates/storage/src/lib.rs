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
const MIGRATIONS: [&str; 4] = [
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
    // Until now there was only one game. The settings in the cloud are of none.
    "
    CREATE TABLE library_place (game TEXT PRIMARY KEY, path_utf16le BLOB NOT NULL) STRICT;
    INSERT INTO library_place SELECT 'kh3-steam', path_utf16le FROM library_folder;
    DROP TABLE library_folder;
    UPDATE preference SET key = 'accepted-build:kh3-steam' WHERE key = 'accepted-build';
    ALTER TABLE cloud_link ADD COLUMN game TEXT;
    UPDATE cloud_link SET game = 'kh3-steam' WHERE id <> 'settings';
",
];
const LANGUAGE: &str = "language";
const GAME: &str = "game";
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
    #[error("the library is of another game: {0}")]
    AnotherGame(String),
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
            Self::Io(_) | Self::AnotherGame(_) => false,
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

    /// With what there is of the game that is being used.
    pub fn load(&self) -> Result<Settings, StorageError> {
        let game = self.preference(GAME)?;
        self.load_for(game.and_then(|id| Game::from_id(&id)).unwrap_or_default())
    }

    pub fn load_for(&self, game: Game) -> Result<Settings, StorageError> {
        let language = self
            .preference(LANGUAGE)?
            .and_then(|code| Language::from_code(&code))
            .unwrap_or_default();
        let accepted_build = self
            .preference(&accepted_build(game))?
            .and_then(|build| build.parse().ok())
            .and_then(BuildId::new);
        Ok(Settings {
            language,
            game,
            game_folder: self.folder(
                "SELECT path_utf16le FROM game_folder WHERE game = ?1",
                [game.id()],
            )?,
            library_folder: self.folder(
                "SELECT path_utf16le FROM library_place WHERE game = ?1",
                [game.id()],
            )?,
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

    pub fn set_game(&self, game: Game) -> Result<(), StorageError> {
        self.set_preference(GAME, game.id())
    }

    pub fn accept_build(&self, game: Game, build: BuildId) -> Result<(), StorageError> {
        self.set_preference(&accepted_build(game), &build.to_string())
    }

    pub fn set_library_folder(&self, game: Game, folder: &Path) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO library_place VALUES (?1, ?2)
             ON CONFLICT (game) DO UPDATE SET path_utf16le = excluded.path_utf16le",
            params![game.id(), windows_path::encode(folder)],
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

    pub fn set_community(&self, value: &str) -> Result<(), StorageError> {
        self.set_preference(COMMUNITY, value)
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

/// Build of the game whose risks the user has accepted, although nobody has tested it.
fn accepted_build(game: Game) -> String {
    format!("accepted-build:{}", game.id())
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
            let game = Game::KingdomHearts3;
            store.set_library_folder(game, &folder).unwrap();
            store.accept_build(game, BuildId::new(7).unwrap()).unwrap();
        }
        let store = SettingsStore::open(&file).unwrap();
        let expected = Settings {
            language: Language::English,
            game: Game::KingdomHearts3,
            game_folder: Some(folder.clone()),
            library_folder: Some(folder),
            accepted_build: BuildId::new(7),
        };
        assert_eq!(store.load().unwrap(), expected);

        store.set_game(Game::KingdomHearts2).unwrap();
        let other = store.load().unwrap();
        assert_eq!(other.game, Game::KingdomHearts2);
        assert_eq!((other.game_folder, other.accepted_build), (None, None));
        assert_eq!(store.load_for(Game::KingdomHearts3).unwrap(), expected);
        store.set_game(Game::KingdomHearts3).unwrap();

        store.set_game_folder(Game::KingdomHearts3, None).unwrap();
        assert_eq!(store.load().unwrap().game_folder, None);
    }

    #[test]
    fn what_was_saved_when_there_was_one_game_is_of_that_game() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("settings.db");
        let folder = PathBuf::from(r"D:\Mods");
        let mut old = Connection::open(&file).unwrap();
        migrate(&mut old, &MIGRATIONS[..3]).unwrap();
        old.execute(
            "INSERT INTO library_folder VALUES (1, ?1)",
            [windows_path::encode(&folder)],
        )
        .unwrap();
        old.execute_batch(
            "INSERT INTO preference VALUES ('accepted-build', '7');
             INSERT INTO cloud_link VALUES ('me', 'profile', 1, 2, x'00');
             INSERT INTO cloud_link VALUES ('me', 'settings', 3, 4, x'00');",
        )
        .unwrap();
        drop(old);

        let store = SettingsStore::open(&file).unwrap();
        let settings = store.load().unwrap();
        assert_eq!(settings.library_folder, Some(folder));
        assert_eq!(settings.accepted_build, BuildId::new(7));

        // The profiles of a game are not missing when another one is looked at.
        let other = "INSERT INTO cloud_link VALUES ('me', 'theirs', 5, 6, x'00', 'other')";
        store.connection.execute(other, []).unwrap();
        let links = store.cloud_links("me", Game::KingdomHearts3).unwrap();
        assert_eq!(
            links.into_keys().collect::<Vec<_>>(),
            ["profile", "settings"]
        );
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
