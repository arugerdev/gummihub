//! What a person can take with them, how their account is deleted and how long things are kept.

use gummi_community::Refusal;
use serde_json::{Value, json};

use crate::community::{Account, DAY, NEWS_DAYS, Outcome, digest, now, other, require};
use crate::db::{Db, values};
use crate::mods::ARRIVING_SECONDS;

/// What was withdrawn or refused, and the names of deleted accounts.
const CLOSED_DAYS: i64 = 90;
/// The Steam account of whoever has stopped playing with friends.
const STEAM_DAYS: i64 = 90;
/// The file of a mod takes much more than what is said about it.
const CLOSED_FILE_DAYS: i64 = 7;
/// Reports that were resolved, and the record of decisions.
const RECORD_DAYS: i64 = 365;

/// The rows of a query about a person, each with the names of its columns.
fn rows(db: &Db, query: &str, me: i64) -> Outcome<Value> {
    let query = format!("SELECT row_to_json(mine)::text FROM ({query}) mine");
    let rows = db.all(&query, &values![me], |row| {
        serde_json::from_str(&row.get::<String>(0)?).map_err(other)
    })?;
    Ok(Value::Array(rows))
}

/// All but the password, the recovery key and the sessions, which are not kept as they are. The
/// pictures go by their identifier.
pub fn export(db: &Db, me: &Account) -> Outcome<Value> {
    let rows = |query| rows(db, query, me.id);
    Ok(json!({
        "account": rows("SELECT handle, name, bio, is_public AS \"isPublic\", role,
            created_at AS \"createdAt\", trusted, second IS NOT NULL AS \"secondFactor\",
            steam::text, steam_at AS \"steamAt\" FROM account WHERE id = $1")?[0],
        "publications": rows("SELECT id, code, kind, listed, pack_id AS \"packId\"
            FROM publication WHERE author = $1")?,
        "versions": rows("SELECT p.code, v.number, v.title, v.summary, v.notes, v.state, v.reason,
            v.sent_at AS \"sentAt\", v.decided_at AS \"decidedAt\", v.pack
            FROM version v JOIN publication p ON p.id = v.publication WHERE p.author = $1
            ORDER BY v.id")?,
        "mods": rows("SELECT p.code, v.id AS version, v.number, s.label, s.authors, s.permission,
            s.permission_note AS \"permissionNote\", s.page, s.needs, s.file_name AS \"fileName\",
            s.size, encode(s.sha256, 'hex') AS sha256,
            s.file IS NOT NULL AND s.report IS NOT NULL AS kept
            FROM sheet s JOIN version v ON v.id = s.version
            JOIN publication p ON p.id = v.publication WHERE p.author = $1 ORDER BY v.id")?,
        "images": rows("SELECT i.id, p.code, v.number, i.position + 1 AS position
            FROM image i JOIN version v ON v.id = i.version
            JOIN publication p ON p.id = v.publication WHERE p.author = $1
            ORDER BY v.id, i.position")?,
        "cloud": rows("SELECT id, name, changed_at AS \"changedAt\", text FROM cloud
            WHERE account = $1")?,
        "comments": rows("SELECT p.code, c.body, c.at, c.removed AS \"removedBecause\"
            FROM comment c JOIN publication p ON p.id = c.publication WHERE c.author = $1")?,
        "ratings": rows("SELECT p.code, r.stars FROM rating r
            JOIN publication p ON p.id = r.publication WHERE r.account = $1")?,
        "favourites": rows("SELECT p.code FROM favourite f
            JOIN publication p ON p.id = f.publication WHERE f.account = $1")?,
        "uses": rows("SELECT p.code FROM usage u
            JOIN publication p ON p.id = u.publication WHERE u.account = $1")?,
        "follows": rows("SELECT a.handle FROM follow f JOIN account a ON a.id = f.followed
            WHERE f.follower = $1")?,
        "friendships": rows("SELECT a.handle, f.accepted, f.asker = $1 AS \"askedByMe\"
            FROM friendship f JOIN account a ON a.id = CASE WHEN f.asker = $1 THEN f.asked ELSE f.asker END
            WHERE $1 IN (f.asker, f.asked)")?,
        "blocks": rows("SELECT a.handle FROM block b JOIN account a ON a.id = b.blocked
            WHERE b.blocker = $1")?,
        "reports": rows("SELECT subject, reason, body, at, upheld FROM report
            WHERE reporter = $1")?,
        "notifications": rows("SELECT n.news, a.handle AS actor, p.code, n.text, n.at
            FROM notification n LEFT JOIN account a ON a.id = n.actor
            LEFT JOIN publication p ON p.id = n.publication WHERE n.account = $1")?,
    }))
}

/// For a while nobody can pass for whoever had that name.
pub fn require_free(db: &Db, handle: &str) -> Outcome<()> {
    let query = "SELECT 1 FROM erased WHERE who = $1 AND at > $2";
    let taken = db.exists(query, &values![digest(handle), now() - CLOSED_DAYS * DAY])?;
    require(!taken, Refusal::HandleTaken)
}

/// The rest of the tables go with the account. Its name stays in the record until it expires.
pub fn erase(db: &Db, handle: &str) -> Outcome<()> {
    let created_at: Option<i64> = db.first(
        "DELETE FROM account WHERE handle = $1 RETURNING created_at",
        &values![handle],
        |row| row.get(0),
    )?;
    let created_at = created_at.ok_or(Refusal::NotFound)?;
    db.execute(
        "INSERT INTO erased VALUES ($1, $2, $3)",
        &values![digest(handle), created_at, now()],
    )?;
    Ok(())
}

pub fn purge(db: &Db) -> Outcome<()> {
    let ago = |days: i64| now() - days * DAY;
    for (query, before) in [
        ("DELETE FROM session WHERE expires_at <= $1", now()),
        ("DELETE FROM notification WHERE at < $1", ago(NEWS_DAYS)),
        (
            "UPDATE account SET steam = NULL, steam_at = NULL WHERE steam_at < $1",
            ago(STEAM_DAYS),
        ),
        (
            "DELETE FROM version WHERE state = 'uploading' AND sent_at < $1",
            now() - ARRIVING_SECONDS,
        ),
        (
            "INSERT INTO leftover SELECT 'mods/' || s.file, 0 FROM sheet s
             JOIN version v ON v.id = s.version
             WHERE s.file IS NOT NULL AND v.state IN ('rejected', 'withdrawn') AND v.closed_at < $1
             ON CONFLICT (key) DO UPDATE SET due = 0",
            ago(CLOSED_FILE_DAYS),
        ),
        (
            "UPDATE sheet SET file = NULL FROM version v WHERE v.id = version
             AND v.state IN ('rejected', 'withdrawn') AND v.closed_at < $1",
            ago(CLOSED_FILE_DAYS),
        ),
        (
            "DELETE FROM version WHERE state IN ('rejected', 'withdrawn') AND closed_at < $1",
            ago(CLOSED_DAYS),
        ),
        (
            "DELETE FROM comment WHERE removed_at < $1",
            ago(CLOSED_DAYS),
        ),
        ("DELETE FROM erased WHERE at < $1", ago(CLOSED_DAYS)),
        (
            "DELETE FROM report WHERE upheld IS NOT NULL AND at < $1",
            ago(RECORD_DAYS),
        ),
        ("DELETE FROM record WHERE at < $1", ago(RECORD_DAYS)),
    ] {
        db.execute(query, &values![before])?;
    }
    db.execute(
        "DELETE FROM publication WHERE id NOT IN (SELECT publication FROM version)",
        &[],
    )?;
    Ok(())
}
