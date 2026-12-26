//! The profiles and settings that a person keeps to have them on all their computers. Only they see them.

use crate::db::{Db, Row, values};
use gummi_community::{
    CloudChange, CloudContent, CloudItem, CloudLine, MAX_SETTINGS_BYTES, Refusal, Reply,
    SETTINGS_ID,
};
use gummi_packages::{MAX_BYTES, Pack};

use crate::community::{Account, GAME, Outcome, now, other, random_id, refuse, require};

const MAX_ITEMS: usize = 100;
const MAX_TOTAL: i64 = 5 * 1024 * 1024;

fn line(row: &Row<'_>) -> Outcome<CloudLine> {
    Ok(CloudLine {
        id: row.get(0)?,
        name: row.get(1)?,
        mods: row.get(2)?,
        revision: row.get(3)?,
        changed_at: row.get(4)?,
    })
}

pub fn list(db: &Db, me: &Account) -> Outcome<Vec<CloudLine>> {
    let query = "SELECT id, name, mods, revision, changed_at FROM cloud WHERE account = $1
                 ORDER BY name, id";

    let lines = db.all(query, &values![me.id], line)?;
    Ok(lines)
}

pub fn read(db: &Db, me: &Account, id: &str) -> Outcome<CloudItem> {
    let query = "SELECT id, name, mods, revision, changed_at, text FROM cloud
                 WHERE account = $1 AND id = $2";
    let found = db.first(query, &values![me.id, id], |row| {
        Ok(CloudItem {
            line: line(row)?,
            text: row.get(5)?,
        })
    });
    Ok(found?.ok_or(Refusal::NotFound)?)
}

struct Item {
    id: String,
    name: String,
    mods: u32,
    text: String,
}

/// Only what it says to be: this is not a place for any file.
fn examine(content: &CloudContent) -> Outcome<Item> {
    match content {
        CloudContent::Profile(text) => {
            require(text.len() as u64 <= MAX_BYTES, Refusal::BadPack)?;
            let pack = Pack::parse(text, GAME).map_err(|_| Refusal::BadPack)?;
            Ok(Item {
                text: pack.to_json().map_err(other)?,
                mods: pack.mods.len() as u32,
                id: pack.id,
                name: pack.name,
            })
        }
        CloudContent::Settings(text) => {
            let is_object = serde_json::from_str::<serde_json::Map<_, _>>(text).is_ok();
            require(
                is_object && text.len() <= MAX_SETTINGS_BYTES,
                Refusal::BadRequest,
            )?;
            Ok(Item {
                id: SETTINGS_ID.into(),
                name: String::new(),
                mods: 0,
                text: text.clone(),
            })
        }
    }
}

/// Only if nobody changed it since the revision that whoever sends it knows.
pub fn save(db: &Db, me: &Account, change: &CloudChange) -> Outcome<CloudLine> {
    let item = examine(&change.content)?;
    let mine = list(db, me)?;
    let known = mine.iter().find(|line| line.id == item.id);
    match (known, change.after) {
        (None, Some(_)) => return refuse(Refusal::NotFound),
        (known, after) => require(known.map(|line| line.revision) == after, Refusal::Changed)?,
    }
    let taken: i64 = db.one(
        "SELECT coalesce(sum(octet_length(text)), 0) FROM cloud WHERE account = $1 AND id <> $2",
        &values![me.id, &item.id],
        |row| row.get(0),
    )?;
    let fits = known.is_some() || mine.len() < MAX_ITEMS;
    require(
        fits && taken + item.text.len() as i64 <= MAX_TOTAL,
        Refusal::CloudFull,
    )?;
    let line = CloudLine {
        id: item.id,
        name: item.name,
        mods: item.mods,
        revision: random_id()?,
        changed_at: now(),
    };
    db.execute("INSERT INTO cloud (account, id, name, mods, text, revision, changed_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (account, id) DO UPDATE SET name = excluded.name,
         mods = excluded.mods, text = excluded.text, revision = excluded.revision,
         changed_at = excluded.changed_at", &values![
            me.id,
            &line.id,
            &line.name,
            line.mods,
            item.text,
            line.revision,
            line.changed_at
        ])?;
    Ok(line)
}

pub fn remove(db: &Db, me: &Account, id: &str) -> Outcome<Reply> {
    db.execute(
        "DELETE FROM cloud WHERE account = $1 AND id = $2",
        &values![me.id, id],
    )?;
    Ok(Reply::Done)
}
