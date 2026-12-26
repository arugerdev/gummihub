//! Copies of the server: how they are made, checked and gone back to.
//!
//! A copy is a text: a line with the SHA-256 of the rest, another that says what it has, and
//! each table as PostgreSQL writes it. The pictures and the mods go beside it.

use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

use gummi_contents::hex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::community::{Community, DAY, MIGRATIONS, Outcome, digest, migrate, now, other};
use crate::db::{Db, values};
use crate::store::{Store, names_in};

/// Less than what the names of deleted accounts are kept, or a copy could bring one back.
const KEPT_DAYS: i64 = 30;
/// What there was before going back to a copy.
const BEFORE_DAYS: i64 = 7;
const PREFIX: &str = "gumminet-";
const ENDING: &str = ".copy";
const FIRST_LINE: &str = "gumminet copy 1 ";
/// In the store.
const FOLDER: &str = "copies";
/// Where each kind of file is in the folder of a copy, and in the store.
const KINDS: [(&str, &str); 2] = [("pictures", "images"), ("mods", "mods")];

/// Each after those that it refers to. Sessions, limits and leftovers are not copied.
const TABLES: [&str; 20] = [
    "account",
    "follow",
    "friendship",
    "block",
    "challenge",
    "publication",
    "version",
    "image",
    "sheet",
    "content",
    "recall",
    "favourite",
    "usage",
    "rating",
    "comment",
    "report",
    "notification",
    "record",
    "cloud",
    "erased",
];
const NUMBERED: [&str; 8] = [
    "account",
    "challenge",
    "publication",
    "version",
    "comment",
    "report",
    "notification",
    "record",
];

#[derive(Serialize, Deserialize)]
struct Contents {
    migrations: usize,
    tables: Vec<Table>,
    pictures: Vec<Kept>,
    /// Only those that had been checked. Older copies have none.
    #[serde(default)]
    mods: Vec<Kept>,
}

#[derive(Serialize, Deserialize)]
struct Table {
    name: String,
    rows: i64,
    bytes: usize,
}

#[derive(Serialize, Deserialize)]
struct Kept {
    id: i64,
    sha256: String,
}

impl Contents {
    /// With the folder of each one, and where it is in the store.
    fn files(&self) -> impl Iterator<Item = (&'static str, String, &Kept)> {
        KINDS
            .into_iter()
            .zip([&self.pictures, &self.mods])
            .flat_map(|((folder, place), files)| {
                files
                    .iter()
                    .map(move |kept| (folder, format!("{place}/{}", kept.id), kept))
            })
    }

    fn summary(&self) -> String {
        let rows = |name| {
            let table = self.tables.iter().find(|table| table.name == name);
            table.map_or(0, |table| table.rows)
        };
        format!(
            "{} accounts, {} publications, {} pictures, {} mods",
            rows("account"),
            rows("publication"),
            self.pictures.len(),
            self.mods.len()
        )
    }
}

fn write_copy(db: &Db) -> Outcome<(Contents, Vec<u8>)> {
    let mut tables = Vec::new();
    let mut body = Vec::new();
    for name in TABLES {
        let start = body.len();
        db.directly(|client| {
            let mut reader = client.copy_out(&format!("COPY {name} TO STDOUT"))?;
            reader.read_to_end(&mut body).map_err(other)
        })?;
        let count = format!("SELECT count(*) FROM {name}");
        tables.push(Table {
            name: name.into(),
            rows: db.one(&count, &[], |row| row.get(0))?,
            bytes: body.len() - start,
        });
    }
    let kept = |query| {
        db.all(query, &[], |row| {
            Ok(Kept {
                id: row.get(0)?,
                sha256: hex(&row.get::<Vec<u8>>(1)?),
            })
        })
    };
    let contents = Contents {
        migrations: MIGRATIONS.len(),
        tables,
        pictures: kept("SELECT id, sha256 FROM image ORDER BY id")?,
        mods: kept(
            "SELECT file, sha256 FROM sheet WHERE file IS NOT NULL AND report IS NOT NULL
             ORDER BY file",
        )?,
    };
    let mut rest = serde_json::to_vec(&contents).map_err(other)?;
    rest.push(b'\n');
    rest.append(&mut body);
    let mut copy = format!("{FIRST_LINE}{}\n", hex(&Sha256::digest(&rest))).into_bytes();
    copy.append(&mut rest);
    Ok((contents, copy))
}

fn read_copy(copy: &[u8]) -> Outcome<(Contents, &[u8])> {
    let damaged = || other("the copy is damaged or is not one");
    let line = |text: &[u8]| text.iter().position(|byte| *byte == b'\n');
    let first = line(copy).ok_or_else(damaged)?;
    let (first, rest) = (&copy[..first], &copy[first + 1..]);
    let sum = first.strip_prefix(FIRST_LINE.as_bytes());
    if sum != Some(hex(&Sha256::digest(rest)).as_bytes()) {
        return Err(damaged());
    }
    let second = line(rest).ok_or_else(damaged)?;
    let contents: Contents = serde_json::from_slice(&rest[..second]).map_err(|_| damaged())?;
    let body = &rest[second + 1..];
    let known = contents
        .tables
        .iter()
        .all(|table| TABLES.contains(&table.name.as_str()));
    let length: usize = contents.tables.iter().map(|table| table.bytes).sum();
    if !known || length != body.len() {
        return Err(damaged());
    }
    if !(1..=MIGRATIONS.len()).contains(&contents.migrations) {
        return Err(other("the copy is from a newer server"));
    }
    Ok((contents, body))
}

fn name_of(db: &Db, at: i64) -> Outcome<String> {
    let query = "SELECT to_char(to_timestamp($1::float8) AT TIME ZONE 'utc', 'YYYYMMDD-HH24MISS')";
    let query = query.replace("$1", &at.to_string());
    let time: String = db.one(&query, &[], |row| row.get(0))?;
    Ok(format!("{PREFIX}{time}{ENDING}"))
}

/// Only those that this program names.
fn is_ours(name: &str) -> bool {
    let time = name
        .strip_prefix(PREFIX)
        .and_then(|name| name.strip_suffix(ENDING));
    time.is_some_and(|time| {
        time.len() == 15
            && time.bytes().enumerate().all(|(index, byte)| match index {
                8 => byte == b'-',
                _ => byte.is_ascii_digit(),
            })
    })
}

struct Made {
    name: String,
    /// The name that one would have if it were made when they stop being kept.
    oldest: String,
    contents: Contents,
    copy: Vec<u8>,
}

fn make(community: &Community) -> Outcome<Made> {
    community.pool.look(|db| {
        let (contents, copy) = write_copy(db)?;
        Ok(Made {
            name: name_of(db, now())?,
            oldest: name_of(db, now() - KEPT_DAYS * DAY)?,
            contents,
            copy,
        })
    })
}

/// The one of each day, beside the files. Without the pictures, which are already there.
pub fn keep(community: &Community) -> Outcome<String> {
    let made = make(community)?;
    let store = &community.store;
    store.put(&format!("{FOLDER}/{}", made.name), &made.copy)?;
    for name in store.names(FOLDER)? {
        if is_ours(&name) && name < made.oldest {
            store.delete(&format!("{FOLDER}/{name}"))?;
        }
    }
    Ok(format!("{}: {}", made.name, made.contents.summary()))
}

pub fn list(community: &Community) -> Outcome<Vec<String>> {
    let mut names = community.store.names(FOLDER)?;
    names.retain(|name| is_ours(name));
    names.sort();
    Ok(names)
}

fn read_file(folder: &Path, kind: &str, kept: &Kept) -> Outcome<Option<Vec<u8>>> {
    let bytes = Store::Folder(folder.join(kind)).get(&kept.id.to_string())?;
    Ok(bytes.filter(|bytes| is_same(bytes, kept)))
}

fn is_same(bytes: &[u8], kept: &Kept) -> bool {
    hex(&Sha256::digest(bytes)) == kept.sha256
}

/// All of it, with the pictures and the mods, for another computer.
pub fn back_up(community: &Community, folder: &Path) -> Outcome<()> {
    let made = make(community)?;
    let mut lost = 0;
    for (kind, key, kept) in made.contents.files() {
        if read_file(folder, kind, kept)?.is_some() {
            continue;
        }
        match community.store.get(&key)? {
            Some(bytes) => Store::Folder(folder.join(kind)).put(&kept.id.to_string(), &bytes)?,
            None => lost += 1,
        }
    }
    Store::Folder(folder.to_owned()).put(&made.name, &made.copy)?;
    println!("{}", folder.join(&made.name).display());
    if lost > 0 {
        println!("WARNING: {lost} files are not in the store");
    } else {
        println!("whole: {}", check(&folder.join(&made.name))?);
    }
    forget_old(folder, &made.oldest)
}

fn forget_old(folder: &Path, oldest: &str) -> Outcome<()> {
    let mut used = HashSet::new();
    for name in names_in(folder)?.into_iter().filter(|name| is_ours(name)) {
        let path = folder.join(&name);
        if name.as_str() < oldest {
            fs::remove_file(&path).map_err(other)?;
            println!("{}: deleted, over {KEPT_DAYS} days old", path.display());
            continue;
        }
        let copy = fs::read(&path).map_err(other)?;
        let Ok((contents, _)) = read_copy(&copy) else {
            println!("WARNING: {} is damaged", path.display());
            // It cannot be known which files it needs.
            return Ok(());
        };
        used.extend(contents.files().map(|(kind, _, kept)| (kind, kept.id)));
    }
    for (kind, _) in KINDS {
        let files = folder.join(kind);
        for name in names_in(&files)? {
            if name
                .parse()
                .is_ok_and(|id: i64| !used.contains(&(kind, id)))
            {
                fs::remove_file(files.join(name)).map_err(other)?;
            }
        }
    }
    Ok(())
}

/// All of it is read. Says what it has.
pub fn check(path: &Path) -> Outcome<String> {
    let copy = fs::read(path).map_err(other)?;
    let (contents, _) = read_copy(&copy)?;
    let folder = path.parent().unwrap_or(Path::new("."));
    for (kind, _, kept) in contents.files() {
        if read_file(folder, kind, kept)?.is_none() {
            let id = kept.id;
            return Err(other(format!("{kind}/{id} is missing or damaged")));
        }
    }
    Ok(contents.summary())
}

/// From a file, or from the store if there is none with that name. What there was is not
/// deleted: it stays for some days in another schema. It is all or nothing, also for whoever is
/// using the server meanwhile.
pub fn restore(community: &Community, name: &str) -> Outcome<()> {
    let path = Path::new(name);
    let outside = path.exists();
    let copy = if outside {
        check(path)?;
        fs::read(path).map_err(other)?
    } else {
        let stored = is_ours(name).then(|| community.store.get(&format!("{FOLDER}/{name}")));
        stored
            .transpose()?
            .flatten()
            .ok_or_else(|| other("there is no such copy"))?
    };
    let (contents, body) = read_copy(&copy)?;
    println!("{}", contents.summary());

    let mut missing = 0;
    for (kind, key, kept) in contents.files() {
        let there = community.store.get(&key)?;
        if there.is_some_and(|bytes| is_same(&bytes, kept)) {
            continue;
        }
        let folder = path.parent().unwrap_or(Path::new("."));
        match outside.then(|| read_file(folder, kind, kept)).transpose()? {
            Some(Some(bytes)) => community.store.put(&key, &bytes)?,
            _ => missing += 1,
        }
    }
    let forgotten = community
        .pool
        .overhaul(|db| replace(db, &community.pool.schema, &contents, body))?;
    println!("accounts deleted since then, that do not come back: {forgotten}");
    if missing > 0 {
        println!("WARNING: {missing} files are no longer in the store");
    }
    println!("what there was is kept for {BEFORE_DAYS} days");
    println!("restored. Everyone has to sign in again");
    Ok(())
}

fn replace(db: &Db, schema: &str, contents: &Contents, mut body: &[u8]) -> Outcome<u64> {
    let before = format!("{schema}_before_{}", now());
    db.batch(&format!(
        "ALTER SCHEMA {schema} RENAME TO {before}; CREATE SCHEMA {schema};"
    ))?;
    migrate(db, contents.migrations)?;
    for table in &contents.tables {
        let (part, rest) = body
            .split_at_checked(table.bytes)
            .ok_or_else(|| other("the copy is cut"))?;
        body = rest;
        let rows = db.directly(|client| {
            let mut writer = client.copy_in(&format!("COPY {} FROM STDIN", table.name))?;
            writer.write_all(part).map_err(other)?;
            Ok(writer.finish()?)
        })?;
        if rows as i64 != table.rows {
            return Err(other(format!("{} has another number of rows", table.name)));
        }
    }
    for table in NUMBERED {
        db.batch(&format!(
            "SELECT setval(pg_get_serial_sequence('{table}', 'id'), coalesce(max(id), 0) + 1, false)
             FROM {table}"
        ))?;
    }
    migrate(db, MIGRATIONS.len())?;

    let erased = db.all(
        &format!("SELECT who, created_at, at FROM {before}.erased"),
        &[],
        |row| {
            Ok((
                row.get::<Vec<u8>>(0)?,
                row.get::<i64>(1)?,
                row.get::<i64>(2)?,
            ))
        },
    )?;
    let accounts = db.all("SELECT id, handle, created_at FROM account", &[], |row| {
        Ok((
            row.get::<i64>(0)?,
            row.get::<String>(1)?,
            row.get::<i64>(2)?,
        ))
    })?;
    let mut forgotten = 0;
    for (id, handle, created_at) in accounts {
        let who = digest(&handle);
        if erased.iter().any(|(w, c, _)| *w == who && *c == created_at) {
            forgotten += db.execute("DELETE FROM account WHERE id = $1", &values![id])?;
        }
    }
    for (who, created_at, at) in &erased {
        db.execute(
            "INSERT INTO erased SELECT $1, $2, $3 WHERE NOT EXISTS
                (SELECT 1 FROM erased WHERE who = $1 AND created_at = $2)",
            &values![who, created_at, at],
        )?;
    }
    // What was known to be harmful still is, and does not come back as if it were not.
    db.batch(&format!(
        "INSERT INTO recall SELECT * FROM {before}.recall ON CONFLICT DO NOTHING;
         UPDATE version v SET state = 'withdrawn', reason = r.reason, closed_at = r.at
         FROM content c JOIN recall r ON r.sha256 = c.sha256
         WHERE c.version = v.id AND v.state IN ('pending', 'approved')"
    ))?;
    // The files of what there was last as long as it.
    db.execute(
        &format!(
            "INSERT INTO leftover
             SELECT 'images/' || id, $1 FROM {before}.image
             WHERE id NOT IN (SELECT id FROM image)
             UNION SELECT 'mods/' || file, $1 FROM {before}.sheet
             WHERE file IS NOT NULL AND file NOT IN
                (SELECT file FROM sheet WHERE file IS NOT NULL)
             UNION SELECT key, due FROM {before}.leftover
             WHERE key NOT IN (SELECT 'images/' || id FROM image)
               AND key NOT IN (SELECT 'mods/' || file FROM sheet WHERE file IS NOT NULL)
             ON CONFLICT DO NOTHING"
        ),
        &values![now() + BEFORE_DAYS * DAY],
    )?;
    Ok(forgotten)
}

/// Deletes what there was before going back to a copy, when its time is over.
pub fn forget_before(db: &Db, schema: &str) -> Outcome<()> {
    let prefix = format!("{schema}_before_");
    let query = "SELECT nspname::text FROM pg_namespace WHERE starts_with(nspname::text, $1)";
    for name in db.all(query, &values![&prefix], |row| row.get::<String>(0))? {
        let at: Option<i64> = name
            .strip_prefix(&prefix)
            .and_then(|time| time.parse().ok());
        if at.is_some_and(|at| at < now() - BEFORE_DAYS * DAY) {
            db.batch(&format!("DROP SCHEMA {name} CASCADE"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
pub const NOT_COPIED: [&str; 4] = ["session", "spent", "leftover", "progress"];
#[cfg(test)]
pub const COPIED: [&str; 20] = TABLES;
