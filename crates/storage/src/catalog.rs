//! Mods, their versions and the profiles that combine them. The files themselves are stored
//! next to this database by the library.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use gummi_core::{
    Content, Mod, ModId, ModManifest, ModReference, ModVersion, Origin, Overlap, Profile,
    ProfileEntry, ProfileId, Provider, RelativePath, Release, RestorePoint, RestorePointId,
    RestoreReason, Role, StoredFile, StoredPath, VersionId,
};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};

use crate::{StorageError, migrate};

const MIGRATIONS: [&str; 7] = [
    "
    CREATE TABLE mod (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL) STRICT;
    CREATE TABLE version (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        mod INTEGER NOT NULL REFERENCES mod (id) ON DELETE CASCADE,
        size INTEGER NOT NULL,
        sha256 BLOB NOT NULL UNIQUE,
        file_name TEXT NOT NULL,
        imported_at INTEGER NOT NULL,
        for_this_game INTEGER NOT NULL
    ) STRICT;
    CREATE TABLE version_file (
        version INTEGER NOT NULL REFERENCES version (id) ON DELETE CASCADE,
        path TEXT NOT NULL,
        PRIMARY KEY (version, path)
    ) STRICT, WITHOUT ROWID;
    CREATE TABLE profile (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL) STRICT;
    CREATE TABLE profile_mod (
        profile INTEGER NOT NULL REFERENCES profile (id) ON DELETE CASCADE,
        mod INTEGER NOT NULL REFERENCES mod (id) ON DELETE CASCADE,
        version INTEGER NOT NULL REFERENCES version (id),
        enabled INTEGER NOT NULL,
        position INTEGER NOT NULL,
        PRIMARY KEY (profile, mod)
    ) STRICT;
    CREATE TABLE active_profile (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        profile INTEGER NOT NULL REFERENCES profile (id)
    ) STRICT;
    INSERT INTO profile (name) VALUES ('Principal');
    INSERT INTO active_profile VALUES (1, last_insert_rowid());
",
    "
    ALTER TABLE profile ADD COLUMN pack_id TEXT;
    UPDATE profile SET pack_id = lower(hex(randomblob(16)));
    CREATE UNIQUE INDEX profile_pack ON profile (pack_id);
    CREATE TABLE missing_mod (
        profile INTEGER NOT NULL REFERENCES profile (id) ON DELETE CASCADE,
        name TEXT NOT NULL,
        file_name TEXT NOT NULL,
        size INTEGER NOT NULL,
        sha256 BLOB NOT NULL,
        position INTEGER NOT NULL,
        PRIMARY KEY (profile, sha256)
    ) STRICT;
    CREATE TABLE restore_point (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        profile INTEGER NOT NULL REFERENCES profile (id) ON DELETE CASCADE,
        applied INTEGER NOT NULL,
        saved_at INTEGER NOT NULL
    ) STRICT;
    CREATE TABLE restore_point_mod (
        point INTEGER NOT NULL REFERENCES restore_point (id) ON DELETE CASCADE,
        name TEXT NOT NULL,
        file_name TEXT NOT NULL,
        size INTEGER NOT NULL,
        sha256 BLOB NOT NULL,
        position INTEGER NOT NULL,
        PRIMARY KEY (point, position)
    ) STRICT;
",
    // Until now every version was a single PAK, stored under the hash of the version.
    "
    ALTER TABLE version ADD COLUMN allowed INTEGER NOT NULL DEFAULT 1;
    ALTER TABLE version ADD COLUMN came_with BLOB;
    CREATE TABLE stored_file (
        version INTEGER NOT NULL REFERENCES version (id) ON DELETE CASCADE,
        role TEXT NOT NULL,
        path TEXT NOT NULL,
        size INTEGER NOT NULL,
        sha256 BLOB NOT NULL,
        PRIMARY KEY (version, role, path)
    ) STRICT, WITHOUT ROWID;
    INSERT INTO stored_file SELECT id, 'pak', 'mod.pak', size, sha256 FROM version;
    CREATE TABLE manifest (
        version INTEGER PRIMARY KEY REFERENCES version (id) ON DELETE CASCADE,
        id TEXT NOT NULL,
        number TEXT NOT NULL
    ) STRICT;
    CREATE TABLE relation (
        version INTEGER NOT NULL REFERENCES version (id) ON DELETE CASCADE,
        id TEXT NOT NULL,
        range TEXT,
        PRIMARY KEY (version, id)
    ) STRICT, WITHOUT ROWID;
",
    // By content, so it also serves the mods that a profile lacks or a restore point names.
    "
    CREATE TABLE origin (
        sha256 BLOB PRIMARY KEY,
        provider TEXT NOT NULL,
        project TEXT NOT NULL,
        release TEXT,
        file TEXT,
        page TEXT NOT NULL
    ) STRICT;
",
    "
    ALTER TABLE origin ADD COLUMN seen INTEGER NOT NULL DEFAULT 1;
    ALTER TABLE profile ADD COLUMN cover TEXT;
    ALTER TABLE profile ADD COLUMN played_at INTEGER;
",
    // Until now there was only one game. One without mods is of the first game that opens it.
    "
    CREATE TABLE owner (id INTEGER PRIMARY KEY CHECK (id = 1), game TEXT NOT NULL) STRICT;
    INSERT INTO owner SELECT 1, 'kh3-steam' WHERE EXISTS (SELECT 1 FROM mod);
",
    // Until now every profile showed all the mods. One that none had goes to the active one.
    "
    CREATE TABLE profile_version (
        profile INTEGER NOT NULL REFERENCES profile (id) ON DELETE CASCADE,
        version INTEGER NOT NULL REFERENCES version (id) ON DELETE CASCADE,
        PRIMARY KEY (profile, version)
    ) STRICT, WITHOUT ROWID;
    INSERT INTO profile_mod
        SELECT active_profile.profile, mod.id,
               (SELECT max(id) FROM version WHERE version.mod = mod.id), 0,
               mod.id + (SELECT coalesce(max(position), 0) FROM profile_mod
                         WHERE profile = active_profile.profile)
        FROM mod, active_profile
        WHERE NOT EXISTS (SELECT 1 FROM profile_mod WHERE profile_mod.mod = mod.id)
        AND EXISTS (SELECT 1 FROM version WHERE version.mod = mod.id);
    INSERT INTO profile_version
        SELECT profile_mod.profile, version.id
        FROM profile_mod JOIN version ON version.mod = profile_mod.mod;
    CREATE TRIGGER entry_added AFTER INSERT ON profile_mod BEGIN
        INSERT OR IGNORE INTO profile_version VALUES (new.profile, new.version);
    END;
    CREATE TRIGGER entry_changed AFTER UPDATE OF version ON profile_mod BEGIN
        INSERT OR IGNORE INTO profile_version VALUES (new.profile, new.version);
    END;
",
];
/// Each one keeps the versions it uses from being deleted.
const MAX_RESTORE_POINTS: i64 = 10;
const MAX_NAME_CHARS: usize = 60;

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("the name is empty or too long")]
    InvalidName,
    #[error("another profile already has that name")]
    NameTaken,
    #[error("there must be at least one profile")]
    LastProfile,
    #[error("two of the files are versions of \"{0}\" here")]
    SameMod(String),
    #[error("the profile or one of its restore points needs that version")]
    VersionInUse,
    #[error("it no longer exists")]
    NotFound,
    #[error(transparent)]
    Storage(#[from] StorageError),
}

impl From<rusqlite::Error> for CatalogError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Storage(error.into())
    }
}

type Result<T> = std::result::Result<T, CatalogError>;

/// A file that has just been validated and is about to become a version.
pub struct NewVersion<'a> {
    pub content: Content,
    pub file_name: &'a str,
    pub imported_at: i64,
    pub for_this_game: bool,
    /// Full paths of the files that its PAKs provide, without repetitions.
    pub paths: &'a [String],
    pub files: &'a [StoredFile],
    pub came_with: Option<[u8; 32]>,
    pub manifest: Option<&'a ModManifest>,
}

/// Where a file is published.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownOrigin {
    pub origin: Origin,
    /// False if only someone else says so, and GummiHub has not got the file from there.
    pub seen: bool,
}

pub struct Catalog {
    connection: Connection,
}

impl Catalog {
    /// `game` is the identifier of the one that its mods are for.
    pub fn open(path: &Path, game: &str) -> std::result::Result<Self, StorageError> {
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        migrate(&mut connection, &MIGRATIONS)?;
        connection.execute("INSERT OR IGNORE INTO owner VALUES (1, ?1)", [game])?;
        let owner: String = connection.query_row("SELECT game FROM owner", [], |row| row.get(0))?;
        if owner != game {
            return Err(StorageError::AnotherGame(owner));
        }
        Ok(Self { connection })
    }

    /// Writes a complete copy of the catalog to a file that must not exist.
    pub fn copy_to(&self, path: &Path) -> Result<()> {
        let target = path.to_str().ok_or(StorageError::InvalidPath)?;
        self.connection.execute("VACUUM INTO ?1", [target])?;
        Ok(())
    }

    /// Sorted by name.
    pub fn mods(&self) -> Result<Vec<Mod>> {
        let mut files = self.stored_files()?;
        let mut manifests = self.manifests()?;
        let mut statement = self.connection.prepare(
            "SELECT mod.id, mod.name, version.id, size, sha256, file_name, imported_at,
                    for_this_game, (SELECT count(*) FROM version_file WHERE version = version.id),
                    allowed, came_with
             FROM mod JOIN version ON version.mod = mod.id
             ORDER BY mod.name COLLATE NOCASE, mod.id, version.id DESC",
        )?;
        let mut rows = statement.query([])?;
        let mut mods: Vec<Mod> = Vec::new();
        while let Some(row) = rows.next()? {
            let id = ModId(row.get(0)?);
            let version_id: i64 = row.get(2)?;
            let files = files.remove(&version_id).unwrap_or_default();
            let inside: u32 = row.get(8)?;
            // What these change is already in the list, like what is in a PAK.
            let is_listed = |role| matches!(role, Role::Pak | Role::Asset | Role::Recipe);
            let loose = files.iter().filter(|file| !is_listed(file.place.role));
            let version = ModVersion {
                id: VersionId(version_id),
                content: Content {
                    size: row.get(3)?,
                    sha256: row.get(4)?,
                },
                file_name: row.get(5)?,
                imported_at: row.get(6)?,
                for_this_game: row.get(7)?,
                file_count: inside + loose.count() as u32,
                files,
                allowed: row.get(9)?,
                came_with: row.get(10)?,
                manifest: manifests.remove(&version_id),
            };
            match mods.last_mut() {
                Some(last) if last.id == id => last.versions.push(version),
                _ => mods.push(Mod {
                    id,
                    name: row.get(1)?,
                    versions: vec![version],
                }),
            }
        }
        Ok(mods)
    }

    fn stored_files(&self) -> Result<BTreeMap<i64, Vec<StoredFile>>> {
        let mut statement = self
            .connection
            .prepare("SELECT version, role, path, size, sha256 FROM stored_file")?;
        let mut rows = statement.query([])?;
        let mut files: BTreeMap<i64, Vec<StoredFile>> = BTreeMap::new();
        while let Some(row) = rows.next()? {
            let (role, path): (String, String) = (row.get(1)?, row.get(2)?);
            let role = Role::ALL.into_iter().find(|known| known.name() == role);
            files.entry(row.get(0)?).or_default().push(StoredFile {
                place: StoredPath {
                    role: role.ok_or(StorageError::Inconsistent)?,
                    path: RelativePath::parse(&path).map_err(|_| StorageError::Inconsistent)?,
                },
                content: Content {
                    size: row.get(3)?,
                    sha256: row.get(4)?,
                },
            });
        }
        Ok(files)
    }

    fn manifests(&self) -> Result<BTreeMap<i64, ModManifest>> {
        let mut statement = self.connection.prepare(
            "SELECT manifest.version, manifest.id, number, relation.id, range
             FROM manifest LEFT JOIN relation ON relation.version = manifest.version",
        )?;
        let mut rows = statement.query([])?;
        let mut manifests = BTreeMap::new();
        while let Some(row) = rows.next()? {
            let (id, number) = (row.get(1)?, row.get(2)?);
            let manifest = manifests.entry(row.get(0)?).or_insert(ModManifest {
                id,
                version: number,
                requires: Vec::new(),
                incompatible: Vec::new(),
            });
            match (row.get(3)?, row.get(4)?) {
                (Some(id), Some(range)) => manifest.requires.push((id, range)),
                (Some(id), None) => manifest.incompatible.push(id),
                _ => {}
            }
        }
        Ok(manifests)
    }

    /// Where the files that are known here are published, by the hash of their version.
    pub fn origins(&self) -> Result<BTreeMap<[u8; 32], KnownOrigin>> {
        let mut statement = self
            .connection
            .prepare("SELECT sha256, provider, project, release, file, page, seen FROM origin")?;
        let mut rows = statement.query([])?;
        let mut origins = BTreeMap::new();
        while let Some(row) = rows.next()? {
            // What an older GummiHub accepted may no longer be valid. It is only information.
            if let Some(origin) = origin_from(row, 1)? {
                let seen = row.get(6)?;
                origins.insert(row.get(0)?, KnownOrigin { origin, seen });
            }
        }
        Ok(origins)
    }

    /// What someone else says never replaces what has been `seen`.
    pub fn set_origin(&mut self, sha256: [u8; 32], origin: &Origin, seen: bool) -> Result<()> {
        let (provider, project, release, file, page) = origin_parts(origin);
        let transaction = self.write()?;
        transaction.execute(
            "DELETE FROM origin WHERE sha256 NOT IN (
                 SELECT sha256 FROM version UNION SELECT sha256 FROM missing_mod
                 UNION SELECT sha256 FROM restore_point_mod)",
            [],
        )?;
        transaction.execute(
            "INSERT INTO origin (sha256, provider, project, release, file, page, seen)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT (sha256) DO UPDATE SET
                 provider = excluded.provider, project = excluded.project,
                 release = excluded.release, file = excluded.file, page = excluded.page,
                 seen = excluded.seen
             WHERE excluded.seen OR NOT origin.seen",
            params![sha256, provider, project, release, file, page, seen],
        )?;
        Ok(transaction.commit()?)
    }

    /// The user accepts that this exact version runs its code.
    pub fn allow(&mut self, version: VersionId) -> Result<()> {
        let changed = self
            .connection
            .execute("UPDATE version SET allowed = 1 WHERE id = ?1", [version.0])?;
        found(changed)
    }

    /// Someone else may have accepted the code in this catalog.
    pub fn ask_again(&mut self) -> Result<()> {
        self.connection.execute(
            "UPDATE version SET allowed = 0
             WHERE id IN (SELECT version FROM stored_file WHERE role NOT IN ('pak', 'asset', 'recipe'))",
            [],
        )?;
        Ok(())
    }

    /// Sorted by name.
    pub fn profiles(&self) -> Result<Vec<Profile>> {
        let mut statement = self
            .connection
            .prepare("SELECT id, name, pack_id, cover, played_at FROM profile ORDER BY name COLLATE NOCASE, id")?;
        let mut profiles = statement
            .query_map([], |row| {
                Ok(Profile {
                    id: ProfileId(row.get(0)?),
                    name: row.get(1)?,
                    entries: Vec::new(),
                    missing: Vec::new(),
                    pack_id: row.get(2)?,
                    cover: row.get(3)?,
                    played_at: row.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for profile in &mut profiles {
            profile.entries = entries(&self.connection, profile.id)?;
            profile.missing = read_references(
                &self.connection,
                "SELECT name, file_name, size, sha256 FROM missing_mod
                 WHERE profile = ?1 ORDER BY position",
                profile.id.0,
            )?;
        }
        Ok(profiles)
    }

    pub fn active_profile(&self) -> Result<ProfileId> {
        let id = self
            .connection
            .query_row("SELECT profile FROM active_profile", [], |row| row.get(0))?;
        Ok(ProfileId(id))
    }

    pub fn version_with(&self, content: Content) -> Result<Option<(ModId, VersionId)>> {
        let found = self
            .connection
            .query_row(
                "SELECT mod, id FROM version WHERE sha256 = ?1",
                [content.sha256],
                |row| Ok((ModId(row.get(0)?), VersionId(row.get(1)?))),
            )
            .optional()?;
        Ok(found)
    }

    /// The mod whose author identifies it like this.
    pub fn mod_with_manifest(&self, id: &str) -> Result<Option<ModId>> {
        let query = "SELECT mod FROM version JOIN manifest ON manifest.version = version.id
             WHERE manifest.id = ?1 LIMIT 1";
        let found = self.connection.query_row(query, [id], |row| row.get(0));
        Ok(found.optional()?.map(ModId))
    }

    /// The files inside the PAKs of a version.
    pub fn paths(&self, version: VersionId) -> Result<BTreeSet<String>> {
        let mut statement = self
            .connection
            .prepare("SELECT path FROM version_file WHERE version = ?1")?;
        let paths = statement.query_map([version.0], |row| row.get(0))?;
        Ok(paths.collect::<rusqlite::Result<_>>()?)
    }

    /// Files that more than one enabled mod of a profile provides.
    pub fn overlaps(&self, profile: &Profile) -> Result<Vec<Overlap>> {
        let mut statement = self.connection.prepare(
            "SELECT a.path FROM version_file a JOIN version_file b ON a.path = b.path
             WHERE a.version = ?1 AND b.version = ?2 ORDER BY a.path",
        )?;
        let enabled: Vec<_> = profile.enabled().collect();
        let mut overlaps = Vec::new();
        for (index, winner) in enabled.iter().enumerate() {
            for loser in &enabled[index + 1..] {
                let files = statement
                    .query_map([winner.version.0, loser.version.0], |row| row.get(0))?
                    .collect::<rusqlite::Result<Vec<String>>>()?;
                if !files.is_empty() {
                    overlaps.push(Overlap {
                        winner: winner.mod_id,
                        loser: loser.mod_id,
                        files,
                    });
                }
            }
        }
        Ok(overlaps)
    }

    pub fn add_mod(&mut self, name: &str, version: NewVersion<'_>) -> Result<ModId> {
        let name = valid_name(name)?;
        let transaction = self.write()?;
        transaction.execute("INSERT INTO mod (name) VALUES (?1)", [name])?;
        let id = ModId(transaction.last_insert_rowid());
        insert_version(&transaction, id, version)?;
        transaction.commit()?;
        Ok(id)
    }

    pub fn add_version(&mut self, mod_id: ModId, version: NewVersion<'_>) -> Result<VersionId> {
        let transaction = self.write()?;
        require(&transaction, "SELECT 1 FROM mod WHERE id = ?1", mod_id.0)?;
        let id = insert_version(&transaction, mod_id, version)?;
        transaction.commit()?;
        Ok(id)
    }

    pub fn rename_mod(&mut self, mod_id: ModId, name: &str) -> Result<()> {
        let name = valid_name(name)?;
        let changed = self.connection.execute(
            "UPDATE mod SET name = ?2 WHERE id = ?1",
            params![mod_id.0, name],
        )?;
        found(changed)
    }

    /// The versions that each profile can use: the ones that were brought for it.
    pub fn versions_in(&self, profile: ProfileId) -> Result<BTreeSet<VersionId>> {
        let query = "SELECT version FROM profile_version WHERE profile = ?1";
        let mut statement = self.connection.prepare(query)?;
        let versions = statement.query_map([profile.0], |row| Ok(VersionId(row.get(0)?)))?;
        Ok(versions.collect::<rusqlite::Result<_>>()?)
    }

    /// Lets a profile use a version, without starting to.
    pub fn offer_version(&mut self, profile: ProfileId, version: VersionId) -> Result<()> {
        self.connection.execute(
            "INSERT OR IGNORE INTO profile_version VALUES (?1, ?2)",
            [profile.0, version.0],
        )?;
        Ok(())
    }

    /// Takes a mod out of one profile. What no other profile needs of it is forgotten, even if
    /// a restore point of this one names it.
    pub fn take_out(&mut self, profile: ProfileId, mod_id: ModId) -> Result<()> {
        let transaction = self.write()?;
        let changed = transaction.execute(
            "DELETE FROM profile_mod WHERE profile = ?1 AND mod = ?2",
            [profile.0, mod_id.0],
        )?;
        found(changed)?;
        transaction.execute(
            "DELETE FROM profile_version WHERE profile = ?1
             AND version IN (SELECT id FROM version WHERE mod = ?2)",
            [profile.0, mod_id.0],
        )?;
        transaction.execute(
            "DELETE FROM version WHERE mod = ?2
             AND id NOT IN (SELECT version FROM profile_version)
             AND sha256 NOT IN (SELECT sha256 FROM missing_mod)
             AND sha256 NOT IN (
                 SELECT sha256 FROM restore_point_mod
                 JOIN restore_point ON restore_point.id = point WHERE profile <> ?1)",
            [profile.0, mod_id.0],
        )?;
        forget_empty(&transaction)?;
        Ok(transaction.commit()?)
    }

    /// Forgets the versions that no profile has and no restore point needs.
    pub fn forget_unused(&mut self) -> Result<()> {
        let transaction = self.write()?;
        transaction.execute(
            "DELETE FROM version WHERE id NOT IN (SELECT version FROM profile_version)
             AND sha256 NOT IN (SELECT sha256 FROM missing_mod)
             AND sha256 NOT IN (SELECT sha256 FROM restore_point_mod)",
            [],
        )?;
        forget_empty(&transaction)?;
        Ok(transaction.commit()?)
    }

    /// Also removes it from every profile.
    pub fn remove_mod(&mut self, mod_id: ModId) -> Result<()> {
        let transaction = self.write()?;
        // Before the versions it refers to.
        transaction.execute("DELETE FROM profile_mod WHERE mod = ?1", [mod_id.0])?;
        let changed = transaction.execute("DELETE FROM mod WHERE id = ?1", [mod_id.0])?;
        found(changed)?;
        Ok(transaction.commit()?)
    }

    /// A profile no longer keeps a version that it does not use.
    pub fn remove_version(&mut self, profile: ProfileId, version: VersionId) -> Result<()> {
        let changed = self.connection.execute(
            "DELETE FROM profile_version WHERE profile = ?1 AND version = ?2
             AND NOT EXISTS (SELECT 1 FROM profile_mod WHERE profile = ?1 AND version = ?2)
             AND NOT EXISTS (
                 SELECT 1 FROM restore_point_mod
                 JOIN restore_point ON restore_point.id = point
                 JOIN version ON version.sha256 = restore_point_mod.sha256
                 WHERE profile = ?1 AND version.id = ?2)",
            [profile.0, version.0],
        )?;
        if changed == 0 {
            return Err(CatalogError::VersionInUse);
        }
        Ok(())
    }

    /// Turns a mod on or off. One without an entry gets its newest version and the highest
    /// priority.
    pub fn set_enabled(&mut self, profile: ProfileId, mod_id: ModId, enabled: bool) -> Result<()> {
        let transaction = self.write()?;
        let changed = transaction.execute(
            "UPDATE profile_mod SET enabled = ?3 WHERE profile = ?1 AND mod = ?2",
            params![profile.0, mod_id.0, enabled],
        )?;
        if changed == 0 && enabled {
            let newest: Option<i64> = transaction.query_row(
                "SELECT max(id) FROM version WHERE mod = ?1",
                [mod_id.0],
                |row| row.get(0),
            )?;
            let newest = VersionId(newest.ok_or(CatalogError::NotFound)?);
            add_first(&transaction, profile, mod_id, newest, true)?;
        }
        Ok(transaction.commit()?)
    }

    /// Makes a profile use one exact version. It does not turn the mod on or off.
    pub fn use_version(
        &mut self,
        profile: ProfileId,
        mod_id: ModId,
        version: VersionId,
    ) -> Result<()> {
        let transaction = self.write()?;
        let belongs = transaction.query_row(
            "SELECT count(*) FROM version WHERE id = ?1 AND mod = ?2",
            [version.0, mod_id.0],
            |row| row.get::<_, bool>(0),
        )?;
        if !belongs {
            return Err(CatalogError::NotFound);
        }
        let changed = transaction.execute(
            "UPDATE profile_mod SET version = ?3 WHERE profile = ?1 AND mod = ?2",
            [profile.0, mod_id.0, version.0],
        )?;
        if changed == 0 {
            add_first(&transaction, profile, mod_id, version, false)?;
        }
        fill_missing(&transaction, version)?;
        Ok(transaction.commit()?)
    }

    /// Moves an enabled mod to a place among the enabled ones. Zero is the highest priority.
    pub fn set_priority(&mut self, profile: ProfileId, mod_id: ModId, place: usize) -> Result<()> {
        let transaction = self.write()?;
        let mut order = entries(&transaction, profile)?;
        let from = order
            .iter()
            .position(|entry| entry.mod_id == mod_id && entry.enabled)
            .ok_or(CatalogError::NotFound)?;
        let moved = order.remove(from);
        let to = order
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.enabled)
            .nth(place)
            .map_or(order.len(), |(index, _)| index);
        order.insert(to, moved);
        // The places of the missing ones are kept, so they return to where they were.
        let mut statement = transaction.prepare(
            "SELECT position FROM profile_mod WHERE profile = ?1 ORDER BY position, mod",
        )?;
        let places = statement
            .query_map([profile.0], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<i64>>>()?;
        drop(statement);
        for (position, entry) in places.iter().zip(&order) {
            transaction.execute(
                "UPDATE profile_mod SET position = ?3 WHERE profile = ?1 AND mod = ?2",
                [profile.0, entry.mod_id.0, *position],
            )?;
        }
        Ok(transaction.commit()?)
    }

    pub fn activate_profile(&mut self, profile: ProfileId) -> Result<()> {
        let changed = self.connection.execute(
            "UPDATE active_profile SET profile = ?1
             WHERE EXISTS (SELECT 1 FROM profile WHERE id = ?1)",
            [profile.0],
        )?;
        found(changed)
    }

    /// Creates a profile, empty or as a copy of another, and makes it the active one.
    pub fn create_profile(&mut self, name: &str, copy_of: Option<ProfileId>) -> Result<ProfileId> {
        let name = valid_name(name)?;
        let transaction = self.write()?;
        require_free_name(&transaction, name, None)?;
        let id = insert_profile(&transaction, name, None)?.0;
        if let Some(source) = copy_of {
            require(
                &transaction,
                "SELECT 1 FROM profile WHERE id = ?1",
                source.0,
            )?;
            transaction.execute(
                "INSERT INTO profile_mod
                 SELECT ?1, mod, version, enabled, position FROM profile_mod WHERE profile = ?2",
                [id, source.0],
            )?;
            transaction.execute(
                "INSERT INTO missing_mod SELECT ?1, name, file_name, size, sha256, position
                 FROM missing_mod WHERE profile = ?2",
                [id, source.0],
            )?;
            transaction.execute(
                "UPDATE profile SET cover = (SELECT cover FROM profile WHERE id = ?2) WHERE id = ?1",
                [id, source.0],
            )?;
        }
        transaction.execute("UPDATE active_profile SET profile = ?1", [id])?;
        transaction.commit()?;
        Ok(ProfileId(id))
    }

    pub fn rename_profile(&mut self, profile: ProfileId, name: &str) -> Result<()> {
        let name = valid_name(name)?;
        let transaction = self.write()?;
        require_free_name(&transaction, name, Some(profile))?;
        let changed = transaction.execute(
            "UPDATE profile SET name = ?2 WHERE id = ?1",
            params![profile.0, name],
        )?;
        found(changed)?;
        Ok(transaction.commit()?)
    }

    /// `None` returns it to the one that GummiHub gives it.
    pub fn set_cover(&mut self, profile: ProfileId, cover: Option<&str>) -> Result<()> {
        let query = "UPDATE profile SET cover = ?2 WHERE id = ?1";
        found(self.connection.execute(query, params![profile.0, cover])?)
    }

    /// The game has been opened with it now.
    pub fn mark_played(&mut self, profile: ProfileId) -> Result<()> {
        let query = "UPDATE profile SET played_at = unixepoch() WHERE id = ?1";
        found(self.connection.execute(query, [profile.0])?)
    }

    /// If it was the active one, another takes its place.
    pub fn remove_profile(&mut self, profile: ProfileId) -> Result<()> {
        let transaction = self.write()?;
        let other: Option<i64> = transaction
            .query_row(
                "SELECT id FROM profile WHERE id <> ?1 ORDER BY name COLLATE NOCASE, id",
                [profile.0],
                |row| row.get(0),
            )
            .optional()?;
        let other = other.ok_or(CatalogError::LastProfile)?;
        transaction.execute(
            "UPDATE active_profile SET profile = ?2 WHERE profile = ?1",
            [profile.0, other],
        )?;
        let changed = transaction.execute("DELETE FROM profile WHERE id = ?1", [profile.0])?;
        found(changed)?;
        Ok(transaction.commit()?)
    }

    /// The mods a profile has on, including the missing ones, from highest to lowest priority.
    pub fn references(&self, profile: ProfileId) -> Result<Vec<ModReference>> {
        references(&self.connection, profile)
    }

    /// Creates a profile with these mods, without starting to use it. It keeps `pack_id`
    /// unless another profile already has it.
    pub fn create_profile_with(
        &mut self,
        name: &str,
        pack_id: &str,
        mods: &[ModReference],
    ) -> Result<ProfileId> {
        let name = valid_name(name)?;
        let transaction = self.write()?;
        require_free_name(&transaction, name, None)?;
        let taken = transaction.query_row(
            "SELECT EXISTS (SELECT 1 FROM profile WHERE pack_id = ?1)",
            [pack_id],
            |row| row.get::<_, bool>(0),
        )?;
        let id = insert_profile(&transaction, name, (!taken).then_some(pack_id))?;
        replace_mods(&transaction, id, mods)?;
        transaction.commit()?;
        Ok(id)
    }

    /// Leaves on exactly these mods and saves the previous ones as a restore point. The rest
    /// of the mods of the profile are kept, turned off.
    pub fn replace_mods(&mut self, profile: ProfileId, mods: &[ModReference]) -> Result<()> {
        let transaction = self.write()?;
        require(
            &transaction,
            "SELECT 1 FROM profile WHERE id = ?1",
            profile.0,
        )?;
        save_restore_point(&transaction, profile, RestoreReason::Replaced)?;
        replace_mods(&transaction, profile, mods)?;
        Ok(transaction.commit()?)
    }

    /// Like `replace_mods`, but only if it still has `seen`. Answers whether it did it.
    pub fn replace_mods_seen(
        &mut self,
        profile: ProfileId,
        seen: &[ModReference],
        mods: &[ModReference],
    ) -> Result<bool> {
        let transaction = self.write()?;
        let contents = |mods: &[ModReference]| mods.iter().map(|m| m.content).collect::<Vec<_>>();
        if contents(&references(&transaction, profile)?) != contents(seen) {
            return Ok(false);
        }
        save_restore_point(&transaction, profile, RestoreReason::Replaced)?;
        replace_mods(&transaction, profile, mods)?;
        transaction.commit()?;
        Ok(true)
    }

    /// Puts a version in the profiles that were missing it.
    pub fn fill_missing(&mut self, version: VersionId) -> Result<()> {
        let transaction = self.write()?;
        fill_missing(&transaction, version)?;
        Ok(transaction.commit()?)
    }

    pub fn save_restore_point(&mut self, profile: ProfileId, reason: RestoreReason) -> Result<()> {
        let transaction = self.write()?;
        save_restore_point(&transaction, profile, reason)?;
        Ok(transaction.commit()?)
    }

    /// Newest first.
    pub fn restore_points(&self, profile: ProfileId) -> Result<Vec<RestorePoint>> {
        restore_points(&self.connection, profile)
    }

    pub fn restore(&mut self, profile: ProfileId, point: RestorePointId) -> Result<()> {
        let points = self.restore_points(profile)?;
        let point = points.into_iter().find(|other| other.id == point);
        self.replace_mods(profile, &point.ok_or(CatalogError::NotFound)?.mods)
    }

    pub fn remove_restore_point(&mut self, point: RestorePointId) -> Result<()> {
        let changed = self
            .connection
            .execute("DELETE FROM restore_point WHERE id = ?1", [point.0])?;
        found(changed)
    }

    /// Immediate, so what is read inside cannot change before it is written.
    fn write(&mut self) -> Result<Transaction<'_>> {
        Ok(self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?)
    }
}

type OriginParts<'a> = (
    &'static str,
    &'a str,
    Option<&'a str>,
    Option<&'a str>,
    &'a str,
);

pub fn origin_parts(origin: &Origin) -> OriginParts<'_> {
    let release = origin.release();
    (
        origin.provider().name(),
        origin.project(),
        release.map(|release| release.tag.as_str()),
        release.map(|release| release.file.as_str()),
        origin.page().as_str(),
    )
}

/// From the column `first`, in the order of `origin_parts`.
pub fn origin_from(row: &Row<'_>, first: usize) -> rusqlite::Result<Option<Origin>> {
    let provider: String = row.get(first)?;
    let project: String = row.get(first + 1)?;
    let release = match (row.get(first + 2)?, row.get(first + 3)?) {
        (Some(tag), Some(file)) => Some(Release { tag, file }),
        _ => None,
    };
    let page: String = row.get(first + 4)?;
    let provider = Provider::from_name(&provider);
    Ok(provider.and_then(|provider| Origin::new(provider, &project, release, Some(&page))))
}

fn entries(connection: &Connection, profile: ProfileId) -> Result<Vec<ProfileEntry>> {
    let mut statement = connection.prepare(
        "SELECT mod, version, enabled FROM profile_mod WHERE profile = ?1 ORDER BY position, mod",
    )?;
    let rows = statement.query_map([profile.0], |row| {
        Ok(ProfileEntry {
            mod_id: ModId(row.get(0)?),
            version: VersionId(row.get(1)?),
            enabled: row.get(2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn forget_empty(transaction: &Transaction<'_>) -> Result<()> {
    let query = "DELETE FROM mod WHERE id NOT IN (SELECT mod FROM version)";
    transaction.execute(query, [])?;
    Ok(())
}

fn insert_version(
    transaction: &Transaction<'_>,
    mod_id: ModId,
    version: NewVersion<'_>,
) -> Result<VersionId> {
    transaction.execute(
        "INSERT INTO version
             (mod, size, sha256, file_name, imported_at, for_this_game, allowed, came_with)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            mod_id.0,
            version.content.size,
            version.content.sha256,
            version.file_name,
            version.imported_at,
            version.for_this_game,
            version.files.iter().all(|file| !file.place.role.is_code()),
            version.came_with,
        ],
    )?;
    let id = transaction.last_insert_rowid();
    for file in version.files {
        transaction.execute(
            "INSERT INTO stored_file VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id,
                file.place.role.name(),
                file.place.path.as_str(),
                file.content.size,
                file.content.sha256,
            ],
        )?;
    }
    if let Some(manifest) = version.manifest {
        transaction.execute(
            "INSERT INTO manifest VALUES (?1, ?2, ?3)",
            params![id, manifest.id, manifest.version],
        )?;
        let required = manifest
            .requires
            .iter()
            .map(|(id, range)| (id, Some(range)));
        let refused = manifest.incompatible.iter().map(|id| (id, None));
        for (other, range) in required.chain(refused) {
            transaction.execute(
                "INSERT INTO relation VALUES (?1, ?2, ?3)",
                params![id, other, range],
            )?;
        }
    }
    let mut statement = transaction.prepare("INSERT INTO version_file VALUES (?1, ?2)")?;
    for path in version.paths {
        statement.execute(params![id, path])?;
    }
    fill_missing(transaction, VersionId(id))?;
    Ok(VersionId(id))
}

fn insert_profile(
    transaction: &Transaction<'_>,
    name: &str,
    pack_id: Option<&str>,
) -> Result<ProfileId> {
    transaction.execute(
        "INSERT INTO profile (name, pack_id)
         VALUES (?1, coalesce(?2, lower(hex(randomblob(16)))))",
        params![name, pack_id],
    )?;
    Ok(ProfileId(transaction.last_insert_rowid()))
}

fn references(connection: &Connection, profile: ProfileId) -> Result<Vec<ModReference>> {
    read_references(
        connection,
        "SELECT name, file_name, size, sha256 FROM (
             SELECT mod.name, file_name, size, sha256, position
             FROM profile_mod
             JOIN mod ON mod.id = profile_mod.mod
             JOIN version ON version.id = profile_mod.version
             WHERE profile = ?1 AND enabled
             UNION ALL
             SELECT name, file_name, size, sha256, position FROM missing_mod WHERE profile = ?1
         ) ORDER BY position",
        profile.0,
    )
}

fn read_references(connection: &Connection, query: &str, id: i64) -> Result<Vec<ModReference>> {
    let mut statement = connection.prepare(query)?;
    let rows = statement.query_map([id], |row| {
        Ok(ModReference {
            name: row.get(0)?,
            file_name: row.get(1)?,
            content: Content {
                size: row.get(2)?,
                sha256: row.get(3)?,
            },
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn replace_mods(
    transaction: &Transaction<'_>,
    profile: ProfileId,
    mods: &[ModReference],
) -> Result<()> {
    transaction.execute("DELETE FROM missing_mod WHERE profile = ?1", [profile.0])?;
    // The ones that stay off go after the new ones.
    for (index, entry) in entries(transaction, profile)?.iter().enumerate() {
        transaction.execute(
            "UPDATE profile_mod SET enabled = 0, position = ?3 WHERE profile = ?1 AND mod = ?2",
            params![profile.0, entry.mod_id.0, mods.len() + index],
        )?;
    }
    let mut used = BTreeSet::new();
    for (position, reference) in (0i64..).zip(mods) {
        let known: Option<(i64, i64)> = transaction
            .query_row(
                "SELECT mod, id FROM version WHERE sha256 = ?1",
                [reference.content.sha256],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((mod_id, version)) = known else {
            transaction.execute(
                "INSERT INTO missing_mod VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    profile.0,
                    reference.name,
                    reference.file_name,
                    reference.content.size,
                    reference.content.sha256,
                    position,
                ],
            )?;
            continue;
        };
        if !used.insert(mod_id) {
            let name =
                transaction.query_row("SELECT name FROM mod WHERE id = ?1", [mod_id], |row| {
                    row.get(0)
                })?;
            return Err(CatalogError::SameMod(name));
        }
        transaction.execute(
            "INSERT OR REPLACE INTO profile_mod VALUES (?1, ?2, ?3, 1, ?4)",
            [profile.0, mod_id, version, position],
        )?;
    }
    Ok(())
}

/// A profile that has on another version of the same mod is left as it is.
fn fill_missing(transaction: &Transaction<'_>, version: VersionId) -> Result<()> {
    const WAITING: &str = "FROM missing_mod
        JOIN version ON version.id = ?1 AND version.sha256 = missing_mod.sha256
        WHERE NOT EXISTS (SELECT 1 FROM profile_mod
            WHERE profile_mod.profile = missing_mod.profile AND profile_mod.mod = version.mod
            AND enabled AND profile_mod.version <> version.id)";
    transaction.execute(
        &format!(
            "INSERT OR REPLACE INTO profile_mod
             SELECT missing_mod.profile, version.mod, version.id, 1, position {WAITING}"
        ),
        [version.0],
    )?;
    transaction.execute(
        "DELETE FROM missing_mod WHERE EXISTS (
             SELECT 1 FROM profile_mod JOIN version ON version.id = profile_mod.version
             WHERE profile_mod.profile = missing_mod.profile AND enabled
             AND version.id = ?1 AND version.sha256 = missing_mod.sha256)",
        [version.0],
    )?;
    Ok(())
}

/// Saves nothing if there are no mods. One that is equal becomes the newest, so it is the last
/// to be discarded.
fn save_restore_point(
    transaction: &Transaction<'_>,
    profile: ProfileId,
    reason: RestoreReason,
) -> Result<()> {
    let mods = references(transaction, profile)?;
    if mods.is_empty() {
        return Ok(());
    }
    let contents = |mods: &[ModReference]| mods.iter().map(|m| m.content).collect::<Vec<_>>();
    let equal = restore_points(transaction, profile)?
        .into_iter()
        .find(|point| contents(&point.mods) == contents(&mods));
    let (applied, saved_at) = match (reason, &equal) {
        (RestoreReason::Replaced, Some(equal)) => {
            (equal.reason == RestoreReason::Applied, Some(equal.saved_at))
        }
        (reason, _) => (reason == RestoreReason::Applied, None),
    };
    if let Some(equal) = equal {
        transaction.execute("DELETE FROM restore_point WHERE id = ?1", [equal.id.0])?;
    }
    transaction.execute(
        "INSERT INTO restore_point (profile, applied, saved_at)
         VALUES (?1, ?2, coalesce(?3, unixepoch()))",
        params![profile.0, applied, saved_at],
    )?;
    let point = transaction.last_insert_rowid();
    for (position, reference) in (0i64..).zip(&mods) {
        transaction.execute(
            "INSERT INTO restore_point_mod VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                point,
                reference.name,
                reference.file_name,
                reference.content.size,
                reference.content.sha256,
                position,
            ],
        )?;
    }
    // Many changes in a row must not take away the last one that was in the game.
    transaction.execute(
        "DELETE FROM restore_point WHERE profile = ?1 AND id NOT IN (
             SELECT id FROM restore_point WHERE profile = ?1 ORDER BY id DESC LIMIT ?2)
         AND id IS NOT (SELECT max(id) FROM restore_point WHERE profile = ?1 AND applied)",
        [profile.0, MAX_RESTORE_POINTS],
    )?;
    Ok(())
}

fn restore_points(connection: &Connection, profile: ProfileId) -> Result<Vec<RestorePoint>> {
    let mut statement = connection.prepare(
        "SELECT id, applied, saved_at FROM restore_point WHERE profile = ?1 ORDER BY id DESC",
    )?;
    let mut points = statement
        .query_map([profile.0], |row| {
            Ok(RestorePoint {
                id: RestorePointId(row.get(0)?),
                reason: if row.get(1)? {
                    RestoreReason::Applied
                } else {
                    RestoreReason::Replaced
                },
                saved_at: row.get(2)?,
                mods: Vec::new(),
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for point in &mut points {
        point.mods = read_references(
            connection,
            "SELECT name, file_name, size, sha256 FROM restore_point_mod
             WHERE point = ?1 ORDER BY position",
            point.id.0,
        )?;
    }
    Ok(points)
}

fn add_first(
    transaction: &Transaction<'_>,
    profile: ProfileId,
    mod_id: ModId,
    version: VersionId,
    enabled: bool,
) -> Result<()> {
    require(
        transaction,
        "SELECT 1 FROM profile WHERE id = ?1",
        profile.0,
    )?;
    transaction.execute(
        "INSERT INTO profile_mod VALUES (?1, ?2, ?3, ?4,
            (SELECT coalesce(min(position), 0) - 1 FROM (
                SELECT position FROM profile_mod WHERE profile = ?1
                UNION ALL SELECT position FROM missing_mod WHERE profile = ?1)))",
        params![profile.0, mod_id.0, version.0, enabled],
    )?;
    Ok(())
}

fn require(connection: &Connection, query: &str, id: i64) -> Result<()> {
    connection
        .query_row(query, [id], |_| Ok(()))
        .optional()?
        .ok_or(CatalogError::NotFound)
}

fn found(changed: usize) -> Result<()> {
    if changed == 0 {
        return Err(CatalogError::NotFound);
    }
    Ok(())
}

fn valid_name(name: &str) -> Result<&str> {
    let name = name.trim();
    let length = name.chars().count();
    if length == 0 || length > MAX_NAME_CHARS || name.chars().any(char::is_control) {
        return Err(CatalogError::InvalidName);
    }
    Ok(name)
}

/// Compared here because SQLite only ignores the case of ASCII letters.
fn require_free_name(
    transaction: &Transaction<'_>,
    name: &str,
    except: Option<ProfileId>,
) -> Result<()> {
    let mut statement = transaction.prepare("SELECT id, name FROM profile")?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let other: String = row.get(1)?;
        if except != Some(ProfileId(row.get(0)?)) && other.to_lowercase() == name.to_lowercase() {
            return Err(CatalogError::NameTaken);
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn mods_that_no_profile_had_are_kept_off_in_the_active_one() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("library.db");
        let mut old = Connection::open(&path).unwrap();
        migrate(&mut old, &MIGRATIONS[..6]).unwrap();
        old.execute_batch(
            "INSERT INTO profile (id, name, pack_id) VALUES (2, 'Segundo', 'b');
             UPDATE active_profile SET profile = 2;
             INSERT INTO mod (id, name) VALUES (1, 'used'), (2, 'loose');
             INSERT INTO version (id, mod, size, sha256, file_name, imported_at, for_this_game)
             VALUES (1, 1, 1, randomblob(32), 'a', 0, 1), (2, 1, 1, randomblob(32), 'b', 0, 1),
                    (3, 2, 1, randomblob(32), 'c', 0, 1);
             INSERT INTO profile_mod VALUES (1, 1, 1, 1, 0);",
        )
        .unwrap();
        drop(old);

        let mut catalog = Catalog::open(&path, "kh3-steam").unwrap();
        let entries = |catalog: &Catalog| -> Vec<Vec<_>> {
            let profiles = catalog.profiles().unwrap();
            let entries = profiles.iter().map(|profile| {
                let entries = profile.entries.iter();
                entries
                    .map(|e| (e.mod_id.0, e.version.0, e.enabled))
                    .collect()
            });
            entries.collect()
        };
        assert_eq!(entries(&catalog), [vec![(1, 1, true)], vec![(2, 3, false)]]);
        let brought = |catalog: &Catalog, id| catalog.versions_in(ProfileId(id)).unwrap().len();
        assert_eq!((brought(&catalog, 1), brought(&catalog, 2)), (2, 1));

        catalog.take_out(ProfileId(2), ModId(2)).unwrap();
        assert_eq!(catalog.mods().unwrap().len(), 1);
    }
}
