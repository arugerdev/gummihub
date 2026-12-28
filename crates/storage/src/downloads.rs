//! What is being downloaded and the sources that the user follows. It is apart from the
//! library, which can be in another disk or be moved meanwhile.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use gummi_core::{Game, Origin, WebAddress};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::catalog::{origin_from, origin_parts};
use crate::{StorageError, migrate, windows_path};

const MIGRATIONS: [&str; 3] = [
    "
    CREATE TABLE source (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        provider TEXT NOT NULL,
        project TEXT NOT NULL COLLATE NOCASE,
        listing TEXT NOT NULL,
        checked_at INTEGER NOT NULL,
        etag TEXT,
        UNIQUE (provider, project)
    ) STRICT;
    CREATE TABLE download (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL,
        address TEXT NOT NULL,
        size INTEGER,
        sha256 BLOB,
        folder_utf16le BLOB NOT NULL,
        purpose TEXT NOT NULL,
        profile INTEGER NOT NULL,
        mod INTEGER,
        state TEXT NOT NULL,
        reason TEXT,
        detail TEXT,
        validator TEXT,
        provider TEXT NOT NULL,
        project TEXT NOT NULL,
        release TEXT,
        file TEXT,
        page TEXT NOT NULL
    ) STRICT;
",
    "ALTER TABLE download ADD COLUMN removed INTEGER NOT NULL DEFAULT 0;",
    "ALTER TABLE download ADD COLUMN game TEXT NOT NULL DEFAULT 'kh3-steam';",
];

type Result<T> = std::result::Result<T, StorageError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DownloadId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(pub i64);

/// Somewhere with mods that the user wants to look at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub id: SourceId,
    pub provider: String,
    pub project: String,
    /// What it had the last time. Its format belongs to whoever reads the source.
    pub listing: String,
    /// Seconds since 1970.
    pub checked_at: i64,
    /// Lets the server answer that nothing has changed.
    pub etag: Option<String>,
}

/// What the file is for, in the profile that was in use when it was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Import,
    /// A new version of this mod.
    Update(i64),
    /// The profile lacks it.
    Complete,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub name: String,
    pub address: WebAddress,
    pub size: Option<u64>,
    pub sha256: Option<[u8; 32]>,
    /// Where all downloads are. Each one has its own folder inside.
    pub folder: PathBuf,
    pub purpose: Purpose,
    pub game: Game,
    /// In the library of that game.
    pub profile: i64,
    pub origin: Origin,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadState {
    /// For its turn, or on its way.
    Waiting,
    Paused,
    Failed {
        reason: String,
        detail: String,
    },
    /// Complete and checked, but not in the library.
    Ready,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    pub id: DownloadId,
    pub request: Request,
    pub state: DownloadState,
    /// What the server called the content of the part that is on disk.
    pub validator: Option<String>,
}

impl Download {
    pub fn folder(&self) -> PathBuf {
        self.request.folder.join(self.id.0.to_string())
    }
}

pub struct DownloadStore {
    connection: Connection,
}

impl DownloadStore {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        migrate(&mut connection, &MIGRATIONS)?;
        Ok(Self { connection })
    }

    pub fn sources(&self) -> Result<Vec<Source>> {
        let mut statement = self.connection.prepare(
            "SELECT id, provider, project, listing, checked_at, etag FROM source ORDER BY id",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(Source {
                id: SourceId(row.get(0)?),
                provider: row.get(1)?,
                project: row.get(2)?,
                listing: row.get(3)?,
                checked_at: row.get(4)?,
                etag: row.get(5)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Adds a source, or replaces what was known of it.
    pub fn save_source(
        &self,
        provider: &str,
        project: &str,
        listing: &str,
        checked_at: i64,
        etag: Option<&str>,
    ) -> Result<()> {
        self.connection.execute(
            "INSERT INTO source (provider, project, listing, checked_at, etag)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (provider, project) DO UPDATE SET
                 listing = excluded.listing, checked_at = excluded.checked_at,
                 etag = excluded.etag",
            params![provider, project, listing, checked_at, etag],
        )?;
        Ok(())
    }

    pub fn remove_source(&self, id: SourceId) -> Result<()> {
        self.connection
            .execute("DELETE FROM source WHERE id = ?1", [id.0])?;
        Ok(())
    }

    /// Oldest first, which is the order in which they are downloaded.
    pub fn downloads(&self) -> Result<Vec<Download>> {
        let query = format!("{SELECT_DOWNLOAD} WHERE NOT removed ORDER BY id");
        self.select(&query)
    }

    /// Those whose files may still be there.
    pub fn removed(&self) -> Result<Vec<Download>> {
        self.select(&format!("{SELECT_DOWNLOAD} WHERE removed"))
    }

    fn select(&self, query: &str) -> Result<Vec<Download>> {
        let mut statement = self.connection.prepare(query)?;
        let mut rows = statement.query([])?;
        let mut downloads = Vec::new();
        while let Some(row) = rows.next()? {
            downloads.push(download(row)?);
        }
        Ok(downloads)
    }

    pub fn download(&self, id: DownloadId) -> Result<Option<Download>> {
        let query = format!("{SELECT_DOWNLOAD} WHERE id = ?1 AND NOT removed");
        self.connection
            .query_row(&query, [id.0], |row| Ok(download(row)))
            .optional()?
            .transpose()
    }

    pub fn add_download(&self, request: &Request) -> Result<DownloadId> {
        let (purpose, target) = match request.purpose {
            Purpose::Import => ("import", None),
            Purpose::Update(id) => ("update", Some(id)),
            Purpose::Complete => ("complete", None),
        };
        let (provider, project, release, file, page) = origin_parts(&request.origin);
        self.connection.execute(
            "INSERT INTO download (name, address, size, sha256, folder_utf16le, purpose, profile,
                 mod, state, provider, project, release, file, page, game)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'waiting', ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                request.name,
                request.address.as_str(),
                request.size,
                request.sha256,
                windows_path::encode(&request.folder),
                purpose,
                request.profile,
                target,
                provider,
                project,
                release,
                file,
                page,
                request.game.id(),
            ],
        )?;
        Ok(DownloadId(self.connection.last_insert_rowid()))
    }

    pub fn set_state(&self, id: DownloadId, state: &DownloadState) -> Result<()> {
        let (name, reason, detail) = match state {
            DownloadState::Waiting => ("waiting", None, None),
            DownloadState::Paused => ("paused", None, None),
            DownloadState::Failed { reason, detail } => ("failed", Some(reason), Some(detail)),
            DownloadState::Ready => ("ready", None, None),
        };
        self.connection.execute(
            "UPDATE download SET state = ?2, reason = ?3, detail = ?4 WHERE id = ?1",
            params![id.0, name, reason, detail],
        )?;
        Ok(())
    }

    pub fn set_validator(&self, id: DownloadId, validator: Option<&str>) -> Result<()> {
        self.connection.execute(
            "UPDATE download SET validator = ?2 WHERE id = ?1",
            params![id.0, validator],
        )?;
        Ok(())
    }

    /// From here on it does not count, but it is still known where its files are.
    pub fn mark_removed(&self, id: DownloadId) -> Result<()> {
        self.connection
            .execute("UPDATE download SET removed = 1 WHERE id = ?1", [id.0])?;
        Ok(())
    }

    pub fn remove_download(&self, id: DownloadId) -> Result<()> {
        self.connection
            .execute("DELETE FROM download WHERE id = ?1", [id.0])?;
        Ok(())
    }

    /// Nothing goes on by itself after closing: connecting is always up to the user.
    pub fn pause_all(&self) -> Result<()> {
        self.connection.execute(
            "UPDATE download SET state = 'paused' WHERE state = 'waiting'",
            [],
        )?;
        Ok(())
    }
}

const SELECT_DOWNLOAD: &str = "SELECT provider, project, release, file, page, id, name, address,
    size, sha256, folder_utf16le, purpose, profile, mod, state, reason, detail, validator, game
    FROM download";

fn download(row: &Row<'_>) -> Result<Download> {
    let address: String = row.get("address")?;
    let folder: Vec<u8> = row.get("folder_utf16le")?;
    let game: String = row.get("game")?;
    let purpose = match (row.get::<_, String>("purpose")?.as_str(), row.get("mod")?) {
        ("import", None) => Purpose::Import,
        ("update", Some(id)) => Purpose::Update(id),
        ("complete", None) => Purpose::Complete,
        _ => return Err(StorageError::Inconsistent),
    };
    let state = match row.get::<_, String>("state")?.as_str() {
        "waiting" => DownloadState::Waiting,
        "paused" => DownloadState::Paused,
        "ready" => DownloadState::Ready,
        "failed" => DownloadState::Failed {
            reason: row.get("reason")?,
            detail: row.get("detail")?,
        },
        _ => return Err(StorageError::Inconsistent),
    };
    Ok(Download {
        id: DownloadId(row.get("id")?),
        request: Request {
            name: row.get("name")?,
            address: WebAddress::parse(&address).ok_or(StorageError::Inconsistent)?,
            size: row.get("size")?,
            sha256: row.get("sha256")?,
            folder: windows_path::decode(&folder).ok_or(StorageError::InvalidPath)?,
            purpose,
            game: Game::from_id(&game).ok_or(StorageError::Inconsistent)?,
            profile: row.get("profile")?,
            origin: origin_from(row, 0)?.ok_or(StorageError::Inconsistent)?,
        },
        state,
        validator: row.get("validator")?,
    })
}
