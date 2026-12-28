//! Mods: what is said about them, and how their files arrive and are checked. Nobody but their
//! author and the reviewers gets one before it is approved.

use std::fs::File;
use std::io::ErrorKind;
use std::path::Path;

use gummi_community::{
    LIMITS, MAX_FIRST_MOD_BYTES, MAX_MOD_BYTES, MAX_NEEDS, ModFile, ModSheet, Need, Permission,
    Recall, Refusal, Release, Report, Sheet, State, read_code,
};
use gummi_contents::{InsideError, Inspection, SourceError, hex, inspect};
use gummi_core::{Origin, Provider, RelativePath, WebAddress};
use gummi_packages::Pack;

use crate::check::{fold, text};
use crate::community::{Account, Outcome, Trouble, Viewer, game_of, now, other, refuse, require};
use crate::db::{Db, Row, Word, values};
use crate::store::{MODS, Store};

/// What was sent is deleted from where it arrived after this.
pub const ARRIVING_SECONDS: i64 = 24 * 3600;
const LABEL: std::ops::RangeInclusive<usize> = 1..=20;

pub fn incoming(file: i64) -> String {
    format!("incoming/{file}")
}

pub fn kept(file: i64) -> String {
    format!("{MODS}/{file}")
}

/// A sheet whose words can be kept.
pub struct Prepared {
    sheet: ModSheet,
    needs: Vec<Need>,
    sha256: Option<Vec<u8>>,
}

impl Prepared {
    pub fn has_file(&self) -> bool {
        self.sheet.file.is_some()
    }

    pub fn words(&self) -> &str {
        &self.sheet.authors
    }
}

/// `publication` is the one that it is another version of.
pub fn prepare(
    db: &Db,
    me: &Account,
    sheet: &ModSheet,
    publication: Option<i64>,
) -> Outcome<Prepared> {
    let note = text(&sheet.permission_note, 0..=500, true)?;
    let page = match &sheet.page {
        Some(page) => Some(WebAddress::parse(page).ok_or(Refusal::BadAddress)?),
        None => None,
    };
    match sheet.permission {
        Permission::Own => {}
        Permission::Granted => require(!note.is_empty(), Refusal::BadText)?,
        Permission::LinkOnly => require(page.is_some(), Refusal::BadAddress)?,
    }
    let is_link = sheet.permission == Permission::LinkOnly;
    require(is_link == sheet.file.is_none(), Refusal::BadRequest)?;
    let (file, sha256) = match &sheet.file {
        Some(file) => {
            let (file, sha256) = check_said(db, me, file, publication)?;
            (Some(file), Some(sha256))
        }
        None => (None, None),
    };
    require(sheet.needs.len() <= MAX_NEEDS, Refusal::BadRequest)?;
    let needs = sheet.needs.iter().map(|need| read_need(db, need));
    let needs: Vec<_> = needs.collect::<Outcome<_>>()?;
    Ok(Prepared {
        sheet: ModSheet {
            version: text(&sheet.version, LABEL, false)?,
            authors: text(&sheet.authors, 1..=200, false)?,
            permission: sheet.permission,
            permission_note: note,
            page: page.map(|page| page.to_string()),
            needs: Vec::new(),
            file,
        },
        needs,
        sha256,
    })
}

/// Only what is written as a code is one: some names have the same letters.
fn read_need(db: &Db, need: &str) -> Outcome<Need> {
    let need = text(need, 1..=80, false)?;
    let code = read_code(&need).filter(|code| code.eq_ignore_ascii_case(&need));
    let Some(code) = code else {
        return Ok(Need {
            name: need,
            code: None,
        });
    };
    let name = db.first(
        "SELECT v.title FROM version v JOIN publication p ON p.id = v.publication
         WHERE p.code = $1 AND p.kind = 'mod' AND v.state = 'approved'
         ORDER BY v.number DESC LIMIT 1",
        &values![&code],
        |row| row.get(0),
    )?;
    Ok(Need {
        name: name.ok_or(Refusal::NeedUnknown)?,
        code: Some(code),
    })
}

fn check_said(
    db: &Db,
    me: &Account,
    file: &ModFile,
    publication: Option<i64>,
) -> Outcome<(ModFile, Vec<u8>)> {
    let path = RelativePath::parse(&text(&file.name, 1..=120, false)?);
    let name = path.map_err(|_| Refusal::BadText)?;
    let lower = name.file_name().to_lowercase();
    let known = lower.ends_with(".pak") || lower.ends_with(".zip");
    require(
        name.components().count() == 1 && known,
        Refusal::FileUnreadable,
    )?;
    let sha256 = unhex(&file.sha256).ok_or(Refusal::BadRequest)?;
    require(file.size > 0, Refusal::FileUnreadable)?;
    require(file.size <= MAX_MOD_BYTES, Refusal::FileTooLarge)?;
    let known_author = me.sends_code()
        || db.exists(
            "SELECT 1 FROM version v JOIN publication p ON p.id = v.publication
             WHERE p.author = $1 AND p.kind = 'mod' AND v.state = 'approved'",
            &values![me.id],
        )?;
    if !known_author {
        let waits = db.exists(
            "SELECT 1 FROM version v JOIN publication p ON p.id = v.publication
             WHERE p.author = $1 AND p.kind = 'mod' AND v.state = 'pending'
               AND p.id IS DISTINCT FROM $2",
            &values![me.id, publication],
        )?;
        require(!waits && file.size <= MAX_FIRST_MOD_BYTES, Refusal::NotYet)?;
    }
    require(!is_known(db, &sha256, publication)?, Refusal::FileKnown)?;
    let file = ModFile {
        name: name.to_string(),
        size: file.size,
        sha256: hex(&sha256),
    };
    Ok((file, sha256))
}

/// The same file is in another mod that waits or that others can see.
fn is_known(db: &Db, sha256: &Vec<u8>, publication: Option<i64>) -> Outcome<bool> {
    db.exists(
        "SELECT 1 FROM sheet s JOIN version v ON v.id = s.version
         WHERE s.sha256 = $1 AND v.publication IS DISTINCT FROM $2
           AND v.state IN ('pending', 'approved')",
        &values![sha256, publication],
    )
}

/// `file` is its name in the store.
pub fn insert(db: &Db, version: i64, prepared: &Prepared, file: Option<i64>) -> Outcome<()> {
    let sheet = &prepared.sheet;
    let needs = serde_json::to_string(&prepared.needs).map_err(other)?;
    db.execute(
        "INSERT INTO sheet (version, label, authors, permission, permission_note, page, needs,
            file, file_name, size, sha256)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
        &values![
            version,
            &sheet.version,
            &sheet.authors,
            Word(sheet.permission),
            &sheet.permission_note,
            &sheet.page,
            needs,
            file,
            sheet.file.as_ref().map(|file| &file.name),
            sheet.file.as_ref().map_or(0, |file| file.size as i64),
            prepared.sha256.clone()
        ],
    )?;
    if let Some(file) = file {
        // Whoever sends it can still write there for a while after it is taken.
        for key in [incoming(file), kept(file)] {
            db.execute(
                "INSERT INTO leftover VALUES ($1, $2)",
                &values![key, now() + ARRIVING_SECONDS],
            )?;
        }
    }
    Ok(())
}

pub fn sheet(db: &Db, version: i64) -> Outcome<Option<Sheet>> {
    db.first(
        "SELECT label, authors, permission, permission_note, page, needs, file_name, size, sha256,
            report FROM sheet WHERE version = $1",
        &values![version],
        |row| {
            let name: Option<String> = row.get(6)?;
            let sha256: Option<Vec<u8>> = row.get(8)?;
            let size: i64 = row.get(7)?;
            let report: Option<String> = row.get(9)?;
            let report = report.map(|report| serde_json::from_str::<Report>(&report));
            Ok(Sheet {
                version: row.get(0)?,
                authors: row.get(1)?,
                permission: row.get::<Word<Permission>>(2)?.0,
                permission_note: row.get(3)?,
                page: row.get(4)?,
                needs: serde_json::from_str(&row.get::<String>(5)?).map_err(other)?,
                file: name.zip(sha256).map(|(name, sha256)| ModFile {
                    name,
                    size: size.unsigned_abs(),
                    sha256: hex(&sha256),
                }),
                report: report.transpose().map_err(other)?,
            })
        },
    )
}

/// A file that has been announced.
pub struct Arriving {
    pub file: i64,
    name: String,
    pub size: u64,
    sha256: Vec<u8>,
    game: String,
}

/// `None` if it had already been taken, because whoever sent it did not get to know.
pub fn arriving(db: &Db, me: &Account, version: i64) -> Outcome<Option<Arriving>> {
    let found = db.first(
        "SELECT v.state, s.file, s.file_name, s.size, s.sha256, p.game
         FROM sheet s JOIN version v ON v.id = s.version
         JOIN publication p ON p.id = v.publication
         WHERE v.id = $1 AND p.author = $2 AND s.file IS NOT NULL",
        &values![version, me.id],
        |row| {
            let arriving = Arriving {
                file: row.get(1)?,
                name: row.get(2)?,
                size: row.get::<i64>(3)?.unsigned_abs(),
                sha256: row.get(4)?,
                game: row.get(5)?,
            };
            Ok((row.get::<Word<State>>(0)?.0, arriving))
        },
    )?;
    match found.ok_or(Refusal::NotFound)? {
        (State::Uploading, arriving) => Ok(Some(arriving)),
        (State::Pending, _) => Ok(None),
        _ => refuse(Refusal::AlreadyDecided),
    }
}

/// Reads what has arrived and leaves the same bytes where nobody else can write.
pub fn look_inside(store: &Store, arriving: &Arriving) -> Outcome<Inspection> {
    let folder = tempfile::TempDir::new().map_err(other)?;
    let path = folder.path().join("sent");
    let found = store.fetch(&incoming(arriving.file), &path, arriving.size)?;
    let same = |content: gummi_core::Content| {
        content.size == arriving.size && content.sha256.as_slice() == arriving.sha256
    };
    require(found.is_some_and(same), Refusal::FileDiffers)?;
    let names = game_of(Some(&arriving.game))?.names();
    let inspection = inspect(&path, &arriving.name, names, LIMITS, folder.path());
    let inspection = inspection.map_err(why)?;
    store.put_file(&kept(arriving.file), &open(&path)?)?;
    Ok(inspection)
}

fn open(path: &Path) -> Outcome<File> {
    File::open(path).map_err(other)
}

fn why(error: InsideError) -> Trouble {
    match error {
        InsideError::Programs(_) => Refusal::FileHasPrograms.into(),
        InsideError::TooLarge => Refusal::FileTooLarge.into(),
        InsideError::Blueprint | InsideError::Package(_) => Refusal::FileNotInstallable.into(),
        // What is wrong inside an archive also comes as one of these.
        InsideError::Source(SourceError::Io(ref inside))
            if !matches!(
                inside.kind(),
                ErrorKind::InvalidData | ErrorKind::UnexpectedEof
            ) =>
        {
            other(error)
        }
        InsideError::Io { .. } => other(error),
        InsideError::Pak(_) | InsideError::Source(_) | InsideError::Manifest(_) => {
            Refusal::FileUnreadable.into()
        }
    }
}

/// It has been checked: from now on it waits for a person to review it.
pub fn accept(
    db: &Db,
    me: &Account,
    version: i64,
    file: &Arriving,
    inspection: &Inspection,
) -> Outcome<()> {
    let report = &inspection.report;
    require(
        report.code.is_empty() || me.sends_code(),
        Refusal::CodeNotAllowed,
    )?;
    let query = "SELECT publication FROM version WHERE id = $1";
    let publication: i64 = db.one(query, &values![version], |row| row.get(0))?;
    require(
        !is_known(db, &file.sha256, Some(publication))?,
        Refusal::FileKnown,
    )?;
    for content in &inspection.contents {
        let sha256 = content.sha256.to_vec();
        let known = db.exists(
            "SELECT 1 FROM content c JOIN version v ON v.id = c.version
             WHERE c.sha256 = $1 AND v.publication <> $2 AND v.state IN ('pending', 'approved')",
            &values![&sha256, publication],
        )?;
        require(!known, Refusal::FileKnown)?;
        let recalled = db.exists("SELECT 1 FROM recall WHERE sha256 = $1", &values![&sha256])?;
        require(!recalled, Refusal::FileRecalled)?;
        db.execute(
            "INSERT INTO content VALUES ($1, $2) ON CONFLICT DO NOTHING",
            &values![version, sha256],
        )?;
    }
    if let Some(id) = &report.id {
        let another = db.exists(
            "SELECT 1 FROM sheet s JOIN version v ON v.id = s.version
             WHERE v.state IN ('pending', 'approved') AND
                ((s.mod_id = $1 AND v.publication <> $2) OR (s.mod_id <> $1 AND v.publication = $2))",
            &values![id, publication],
        )?;
        require(!another, Refusal::AnotherMod)?;
    }
    let label = report.version.as_deref();
    let label = label.map(|label| text(label, LABEL, false)).transpose()?;
    db.execute(
        "UPDATE sheet SET report = $2, mod_id = $3, label = coalesce($4, label) WHERE version = $1",
        &values![
            version,
            serde_json::to_string(report).map_err(other)?,
            &report.id,
            &label
        ],
    )?;
    let changed = db.execute(
        "UPDATE version SET state = 'pending', sent_at = $2, mods = $3, search = search || $4
         WHERE id = $1 AND state = 'uploading'",
        &values![
            version,
            now(),
            report.mods.len(),
            format!(" {}", fold(&report.mods.join(" ")))
        ],
    )?;
    require(changed == 1, Refusal::AlreadyDecided)?;
    db.execute(
        "DELETE FROM leftover WHERE key = $1",
        &values![kept(file.file)],
    )?;
    Ok(())
}

/// What `author` was sending and did not get to arrive, or only one of them.
pub fn discard(db: &Db, author: i64, version: Option<i64>) -> Outcome<u64> {
    let gone = db.execute(
        "DELETE FROM version WHERE state = 'uploading' AND ($2::int8 IS NULL OR id = $2)
         AND publication IN (SELECT id FROM publication WHERE author = $1)",
        &values![author, version],
    )?;
    db.execute(
        "DELETE FROM publication WHERE author = $1
         AND id NOT IN (SELECT publication FROM version)",
        &values![author],
    )?;
    Ok(gone)
}

/// Where it is in the store, if they can have it.
pub fn file(db: &Db, viewer: Viewer<'_>, version: i64) -> Outcome<String> {
    let me = viewer.map_or(0, |account| account.id);
    let found: Option<i64> = db.first(
        "SELECT s.file FROM sheet s JOIN version v ON v.id = s.version
         JOIN publication p ON p.id = v.publication JOIN account a ON a.id = p.author
         WHERE v.id = $1 AND s.file IS NOT NULL AND s.report IS NOT NULL AND (
            (v.state = 'approved' AND a.suspended IS NULL) OR p.author = $2 OR $3)",
        &values![version, me, viewer.is_some_and(Account::reviews)],
        |row| row.get(0),
    )?;
    Ok(kept(found.ok_or(Refusal::NotFound)?))
}

/// The versions of a mod that anyone can have.
const RELEASES: &str = "
    SELECT p.code, v.number, v.id, s.label, v.title, a.name, v.decided_at, s.file_name, s.size,
        s.sha256, v.mods, s.needs
    FROM publication p JOIN account a ON a.id = p.author AND a.suspended IS NULL
    JOIN version v ON v.publication = p.id AND v.state = 'approved'
    JOIN sheet s ON s.version = v.id
    WHERE p.kind = 'mod'";

fn read_release(row: &Row<'_>) -> Outcome<Release> {
    let name: Option<String> = row.get(7)?;
    let sha256: Option<Vec<u8>> = row.get(9)?;
    let size: i64 = row.get(8)?;
    Ok(Release {
        code: row.get(0)?,
        number: row.get(1)?,
        version: row.get(2)?,
        label: row.get(3)?,
        title: row.get(4)?,
        author: row.get(5)?,
        at: row.get(6)?,
        file: name.zip(sha256).map(|(name, sha256)| ModFile {
            name,
            size: size.unsigned_abs(),
            sha256: hex(&sha256),
        }),
        mods: row.get(10)?,
        needs: serde_json::from_str(&row.get::<String>(11)?).map_err(other)?,
    })
}

pub fn release(db: &Db, code: &str, number: Option<i64>) -> Outcome<Release> {
    let query = format!(
        "{RELEASES} AND p.code = $1 AND ($2::int8 IS NULL OR v.number = $2)
         ORDER BY v.number DESC LIMIT 1"
    );
    let found = db.first(&query, &values![read_code(code), number], read_release)?;
    Ok(found.ok_or(Refusal::NotFound)?)
}

pub fn releases(db: &Db) -> Outcome<Vec<Release>> {
    let query = format!(
        "{RELEASES} AND p.listed AND v.number = (SELECT max(number) FROM version
            WHERE publication = p.id AND state = 'approved') ORDER BY p.id"
    );
    db.all(&query, &[], read_release)
}

/// Says of each mod of a pack where it is in the network, whatever whoever sent it said. One
/// that is only found with its code is only told if they already gave that code.
pub fn place(db: &Db, pack: &mut Pack) -> Outcome<()> {
    let wanted: Vec<_> = pack.mods.iter().map(|m| hex(&m.content.sha256)).collect();
    let found = db.all(
        "SELECT DISTINCT ON (c.sha256, p.id) c.sha256, p.code, v.number, s.file_name, p.listed
         FROM content c JOIN version v ON v.id = c.version AND v.state = 'approved'
         JOIN sheet s ON s.version = v.id AND s.file IS NOT NULL
         JOIN publication p ON p.id = v.publication
         JOIN account a ON a.id = p.author AND a.suspended IS NULL
         WHERE c.sha256 IN (SELECT decode(wanted, 'hex')
            FROM jsonb_array_elements_text($1::text::jsonb) AS wanted)
         ORDER BY c.sha256, p.id, v.number DESC",
        &values![serde_json::to_string(&wanted).map_err(other)?],
        |row| {
            let release = gummi_core::Release {
                tag: row.get::<i64>(2)?.to_string(),
                file: row.get(3)?,
            };
            let origin = Origin::new(
                Provider::Network,
                &row.get::<String>(1)?,
                Some(release),
                None,
            );
            let sha256: [u8; 32] = row
                .get::<Vec<u8>>(0)?
                .try_into()
                .map_err(|_| other("a content has no valid hash"))?;
            Ok((sha256, origin, row.get::<bool>(4)?))
        },
    )?;
    let mut said = std::mem::take(&mut pack.origins);
    for (sha256, origin, listed) in found {
        let Some(origin) = origin else { continue };
        let given = said
            .get(&sha256)
            .is_some_and(|said| said.is_same_project(Provider::Network, origin.project()));
        if listed || given {
            pack.origins.insert(sha256, origin);
        }
    }
    said.retain(|sha256, origin| {
        origin.provider() != Provider::Network && !pack.origins.contains_key(sha256)
    });
    pack.origins.append(&mut said);
    Ok(())
}

/// Someone already refused or withdrew that same file.
pub fn was_refused(db: &Db, version: i64) -> Outcome<bool> {
    db.exists(
        "SELECT 1 FROM sheet mine JOIN sheet s ON s.sha256 = mine.sha256
         JOIN version v ON v.id = s.version AND v.reason IS NOT NULL
         WHERE mine.version = $1 AND s.version <> $1",
        &values![version],
    )
}

/// Marks what there is in the versions of a mod as harmful, also if it was no longer there.
pub fn recall(db: &Db, publication: i64, version: Option<i64>, reason: &str) -> Outcome<u64> {
    db.execute(
        "INSERT INTO recall SELECT DISTINCT ON (c.sha256) c.sha256, p.code, v.title, $3, $4
         FROM content c JOIN version v ON v.id = c.version
         JOIN publication p ON p.id = v.publication
         WHERE p.id = $1 AND ($2::int8 IS NULL OR v.id = $2)
           AND v.state IN ('approved', 'withdrawn')
         ON CONFLICT DO NOTHING",
        &values![publication, version, reason, now()],
    )
}

pub fn recalls(db: &Db) -> Outcome<Vec<Recall>> {
    let query = "SELECT sha256, code, title, reason, at FROM recall ORDER BY at DESC, sha256";
    let read = |row: &Row<'_>| {
        Ok(Recall {
            sha256: hex(&row.get::<Vec<u8>>(0)?),
            code: row.get(1)?,
            title: row.get(2)?,
            reason: row.get(3)?,
            at: row.get(4)?,
        })
    };
    db.all(query, &[], read)
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let digits = text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_hexdigit());
    let byte = |start: usize| u8::from_str_radix(text.get(start..start + 2)?, 16).ok();
    digits.then(|| (0..64).step_by(2).map(byte).collect())?
}
