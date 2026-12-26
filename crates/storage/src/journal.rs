//! Record of one installation: which files GummiHub manages and the operation in progress.
//! It lives next to the files it describes, so both are moved, copied or deleted together.

use std::path::Path;
use std::time::Duration;

use gummi_core::{Content, ManagedFile, Original, RelativePath};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, Transaction, params};

use crate::{StorageError, migrate};

const MIGRATIONS: [&str; 1] = ["
    CREATE TABLE operation (id INTEGER PRIMARY KEY AUTOINCREMENT) STRICT;
    CREATE TABLE step (
        operation INTEGER NOT NULL REFERENCES operation (id),
        sequence INTEGER NOT NULL,
        path TEXT NOT NULL,
        before_size INTEGER, before_sha256 BLOB,
        after_size INTEGER, after_sha256 BLOB,
        source TEXT,
        undo TEXT,
        PRIMARY KEY (operation, sequence)
    ) STRICT;
    CREATE TABLE managed_file (
        path TEXT PRIMARY KEY,
        size INTEGER NOT NULL, sha256 BLOB NOT NULL,
        original_size INTEGER, original_sha256 BLOB,
        backup TEXT
    ) STRICT;
    CREATE TABLE created_folder (path TEXT PRIMARY KEY) STRICT;
    CREATE TABLE leftover (name TEXT PRIMARY KEY, preserve_as TEXT) STRICT;
"];

/// One file change. `source` and `undo` are names inside GummiHub's folder. Which of them
/// exist tells how far the step got, so no progress has to be written while it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub path: RelativePath,
    pub before: Option<Content>,
    pub after: Option<Content>,
    /// Holds `after` until it is moved into place.
    pub source: Option<String>,
    /// Receives `before` when it is moved out of the way.
    pub undo: Option<String>,
}

#[derive(Debug)]
pub struct Operation {
    pub id: i64,
    pub steps: Vec<Step>,
}

/// A file in GummiHub's folder that is no longer needed there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leftover {
    pub name: String,
    /// Set when the content belongs to the user and must be kept under this name.
    pub preserve_as: Option<String>,
}

pub struct Journal {
    connection: Connection,
}

impl Journal {
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        Self::from_connection(Connection::open(path)?)
    }

    /// Fails instead of creating the file when it does not exist.
    pub fn open_existing(path: &Path) -> Result<Self, StorageError> {
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        Self::from_connection(Connection::open_with_flags(path, flags)?)
    }

    fn from_connection(mut connection: Connection) -> Result<Self, StorageError> {
        connection.busy_timeout(Duration::from_secs(5))?;
        // An operation must be on disk before the first file moves.
        connection.pragma_update(None, "synchronous", "FULL")?;
        migrate(&mut connection, &MIGRATIONS)?;
        Ok(Self { connection })
    }

    pub fn pending(&self) -> Result<Option<Operation>, StorageError> {
        let id = self
            .connection
            .query_row("SELECT id FROM operation", [], |row| row.get(0))
            .optional()?;
        let Some(id) = id else { return Ok(None) };
        let mut statement = self.connection.prepare(
            "SELECT path, before_size, before_sha256, after_size, after_sha256, source, undo
             FROM step WHERE operation = ?1 ORDER BY sequence",
        )?;
        let mut rows = statement.query([id])?;
        let mut steps = Vec::new();
        while let Some(row) = rows.next()? {
            steps.push(Step {
                path: path(row, 0)?,
                before: content(row, 1)?,
                after: content(row, 3)?,
                source: row.get(5)?,
                undo: row.get(6)?,
            });
        }
        Ok(Some(Operation { id, steps }))
    }

    pub fn managed(&self) -> Result<Vec<ManagedFile>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT path, size, sha256, original_size, original_sha256, backup
             FROM managed_file ORDER BY path",
        )?;
        let mut rows = statement.query([])?;
        let mut files = Vec::new();
        while let Some(row) = rows.next()? {
            let original = match (content(row, 3)?, row.get(5)?) {
                (None, None) => None,
                (Some(content), Some(backup)) => Some(Original {
                    content,
                    backup,
                    backup_available: false,
                }),
                _ => return Err(StorageError::Inconsistent),
            };
            files.push(ManagedFile {
                path: path(row, 0)?,
                content: content(row, 1)?.ok_or(StorageError::Inconsistent)?,
                original,
            });
        }
        Ok(files)
    }

    /// Durably announces an operation. `steps` receives its identifier to name backups.
    pub fn begin(
        &mut self,
        steps: impl FnOnce(i64) -> Vec<Step>,
        new_folders: &[RelativePath],
    ) -> Result<Operation, StorageError> {
        let transaction = self.connection.transaction()?;
        transaction.execute("INSERT INTO operation DEFAULT VALUES", [])?;
        let id = transaction.last_insert_rowid();
        let steps = steps(id);
        for (sequence, step) in (0i64..).zip(&steps) {
            transaction.execute(
                "INSERT INTO step VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id,
                    sequence,
                    step.path.as_str(),
                    step.before.map(|before| before.size),
                    step.before.map(|before| before.sha256),
                    step.after.map(|after| after.size),
                    step.after.map(|after| after.sha256),
                    step.source,
                    step.undo,
                ],
            )?;
        }
        for folder in new_folders {
            transaction.execute(
                "INSERT OR IGNORE INTO created_folder VALUES (?1)",
                [folder.as_str()],
            )?;
        }
        transaction.commit()?;
        Ok(Operation { id, steps })
    }

    /// The point of no return: from here the new state is the real one.
    pub fn commit(
        &mut self,
        operation: &Operation,
        managed: &[ManagedFile],
        leftovers: &[Leftover],
    ) -> Result<(), StorageError> {
        let transaction = self.connection.transaction()?;
        transaction.execute("DELETE FROM managed_file", [])?;
        for file in managed {
            let original = file.original.as_ref();
            transaction.execute(
                "INSERT INTO managed_file VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    file.path.as_str(),
                    file.content.size,
                    file.content.sha256,
                    original.map(|original| original.content.size),
                    original.map(|original| original.content.sha256),
                    original.map(|original| &original.backup),
                ],
            )?;
        }
        end(&transaction, operation.id, leftovers)?;
        Ok(transaction.commit()?)
    }

    /// Forgets an operation whose changes have been undone. Managed files stay as they were.
    pub fn abandon(
        &mut self,
        operation: &Operation,
        leftovers: &[Leftover],
    ) -> Result<(), StorageError> {
        let transaction = self.connection.transaction()?;
        end(&transaction, operation.id, leftovers)?;
        Ok(transaction.commit()?)
    }

    pub fn leftovers(&self) -> Result<Vec<Leftover>, StorageError> {
        let mut statement = self
            .connection
            .prepare("SELECT name, preserve_as FROM leftover")?;
        let rows = statement.query_map([], |row| {
            Ok(Leftover {
                name: row.get(0)?,
                preserve_as: row.get(1)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn forget_leftover(&self, name: &str) -> Result<(), StorageError> {
        self.connection
            .execute("DELETE FROM leftover WHERE name = ?1", [name])?;
        Ok(())
    }

    /// Folders GummiHub created, innermost first.
    pub fn created_folders(&self) -> Result<Vec<RelativePath>, StorageError> {
        let mut statement = self
            .connection
            .prepare("SELECT path FROM created_folder ORDER BY length(path) DESC")?;
        let mut rows = statement.query([])?;
        let mut folders = Vec::new();
        while let Some(row) = rows.next()? {
            folders.push(path(row, 0)?);
        }
        Ok(folders)
    }

    pub fn forget_folder(&self, folder: &RelativePath) -> Result<(), StorageError> {
        self.connection.execute(
            "DELETE FROM created_folder WHERE path = ?1",
            [folder.as_str()],
        )?;
        Ok(())
    }
}

fn end(
    transaction: &Transaction<'_>,
    operation: i64,
    leftovers: &[Leftover],
) -> Result<(), StorageError> {
    for leftover in leftovers {
        transaction.execute(
            "INSERT OR REPLACE INTO leftover VALUES (?1, ?2)",
            params![leftover.name, leftover.preserve_as],
        )?;
    }
    transaction.execute("DELETE FROM step WHERE operation = ?1", [operation])?;
    transaction.execute("DELETE FROM operation WHERE id = ?1", [operation])?;
    Ok(())
}

fn path(row: &Row<'_>, index: usize) -> Result<RelativePath, StorageError> {
    RelativePath::parse(&row.get::<_, String>(index)?).map_err(|_| StorageError::Inconsistent)
}

fn content(row: &Row<'_>, index: usize) -> Result<Option<Content>, StorageError> {
    match (row.get(index)?, row.get(index + 1)?) {
        (None, None) => Ok(None),
        (Some(size), Some(sha256)) => Ok(Some(Content { size, sha256 })),
        _ => Err(StorageError::Inconsistent),
    }
}
