//! Accounts and what there is between them.

use crate::db::{Db, Value, Word, values};
use gummi_community::{
    About, Friend, Friendship, Kind, Me, Mine, News, Notification, Person, PersonLine, Refusal,
    Reply, Role, State,
};

use crate::check::text;
use crate::community::{Account, Notice, Outcome, Viewer, notify, now, refuse, require};
use crate::mods;
use crate::publications::{by_author, favourites_of, images_of, pattern, person_line};

fn lines(db: &Db, query: &str, values: &[Value]) -> Outcome<Vec<PersonLine>> {
    let lines = db.all(query, values, |row| person_line(row, 0))?;
    Ok(lines)
}

/// Only those who want to be found.
pub fn search(db: &Db, words: &str) -> Outcome<Vec<PersonLine>> {
    lines(
        db,
        "SELECT handle, name FROM account
         WHERE is_public AND suspended IS NULL
           AND handle || ' ' || lower(name) LIKE $1 ESCAPE '\\'
         ORDER BY (SELECT count(*) FROM follow WHERE followed = account.id) DESC, handle
         LIMIT 60",
        &values![pattern(words.trim())],
    )
}

/// Someone who can be written to. `me` cannot be asked for.
pub fn other_person(db: &Db, me: &Account, handle: &str) -> Outcome<i64> {
    require(handle != me.handle, Refusal::OwnContent)?;
    let found = db.first(
        "SELECT id FROM account WHERE handle = $1 AND suspended IS NULL",
        &values![handle],
        |row| row.get(0),
    )?;
    Ok(found.ok_or(Refusal::NotFound)?)
}

fn blocks(db: &Db, one: i64, other: i64) -> Outcome<bool> {
    db.exists(
        "SELECT 1 FROM block WHERE (blocker = $1 AND blocked = $2)
         OR (blocker = $2 AND blocked = $1)",
        &values![one, other],
    )
}

fn friendship(db: &Db, me: i64, other: i64) -> Outcome<Friendship> {
    let found: Option<(i64, bool)> = db.first(
        "SELECT asker, accepted FROM friendship
             WHERE (asker = $1 AND asked = $2) OR (asker = $2 AND asked = $1)",
        &values![me, other],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(match found {
        None => Friendship::None,
        Some((_, true)) => Friendship::Friends,
        Some((asker, false)) if asker == me => Friendship::Asked,
        Some(_) => Friendship::Asking,
    })
}

pub fn person(db: &Db, viewer: Viewer<'_>, handle: &str) -> Outcome<Person> {
    let reviews = viewer.is_some_and(Account::reviews);
    let found = db.first(
        "SELECT id, name, bio, is_public, role, suspended, created_at,
                (SELECT count(*) FROM follow WHERE followed = account.id),
                (SELECT count(DISTINCT p.challenge) FROM publication p
                    JOIN version v ON v.publication = p.id
                    WHERE p.author = account.id AND v.state = 'approved'),
                (SELECT count(DISTINCT u.account) FROM usage u
                    JOIN publication p ON p.id = u.publication WHERE p.author = account.id), trusted
             FROM account WHERE handle = $1",
        &values![handle],
        |row| {
            let about = About {
                bio: row.get(2)?,
                since: row.get(6)?,
                challenges: row.get(8)?,
                users: row.get(9)?,
                favourites: Vec::new(),
            };
            let person = Person {
                handle: handle.to_owned(),
                name: row.get(1)?,
                role: row.get::<Word<Role>>(4)?.0,
                about: Some(about),
                followers: row.get(7)?,
                publications: Vec::new(),
                following: false,
                friendship: Friendship::None,
                blocked: false,
                is_me: false,
                suspended: row.get(5)?,
                trusted: reviews && row.get(10)?,
            };
            Ok((row.get::<i64>(0)?, row.get::<bool>(3)?, person))
        },
    )?;
    let Some((id, is_public, mut person)) = found else {
        return refuse(Refusal::NotFound);
    };
    require(person.suspended.is_none() || reviews, Refusal::NotFound)?;
    if let Some(me) = viewer {
        let marked = |query: &str| db.exists(query, &values![me.id, id]);
        person.is_me = me.id == id;
        person.friendship = friendship(db, me.id, id)?;
        person.following = marked("SELECT 1 FROM follow WHERE follower = $1 AND followed = $2")?;
        person.blocked = marked("SELECT 1 FROM block WHERE blocker = $1 AND blocked = $2")?;
    }
    person.publications = by_author(db, handle)?;
    let near = person.is_me || person.friendship == Friendship::Friends;
    if is_public || near || reviews {
        if let Some(about) = &mut person.about {
            about.favourites = favourites_of(db, handle)?;
        }
    } else {
        person.about = None;
    }
    Ok(person)
}

/// The numbers that Steam gives to the accounts of people.
const STEAM: std::ops::RangeInclusive<i64> = 76_561_197_960_265_729..=76_561_202_255_233_023;

/// It is not checked that the account is theirs. Whoever says another one only gets that their
/// friends call someone who does not know them: Steam says who is calling, and the mod answers
/// nobody else.
pub fn meet(db: &Db, me: &Account, steam: &str) -> Outcome<Vec<Friend>> {
    let steam: i64 = steam.parse().map_err(|_| Refusal::BadRequest)?;
    require(STEAM.contains(&steam), Refusal::BadRequest)?;
    db.execute(
        "UPDATE account SET steam = $2, steam_at = $3 WHERE id = $1",
        &values![me.id, steam, now()],
    )?;
    db.all(
        &format!(
            "SELECT a.handle, a.name, a.steam {FRIENDS}
             WHERE $1 IN (f.asker, f.asked) AND f.accepted ORDER BY a.name"
        ),
        &values![me.id],
        |row| {
            Ok(Friend {
                handle: row.get(0)?,
                name: row.get(1)?,
                steam: row.get::<Option<i64>>(2)?.map(|steam| steam.to_string()),
            })
        },
    )
}

const FRIENDS: &str = "FROM friendship f
    JOIN account a ON a.id = CASE WHEN f.asker = $1 THEN f.asked ELSE f.asker END
        AND a.suspended IS NULL";

pub fn me(db: &Db, me: &Account) -> Outcome<Me> {
    let friends = format!("SELECT a.handle, a.name {FRIENDS}");
    let mut publications = db.all(
        "SELECT p.code, p.kind, v.title, p.listed, p.pack_id, v.number, v.state, v.reason,
                EXISTS (SELECT 1 FROM version WHERE publication = p.id AND state = 'approved'),
                v.id, v.summary
             FROM publication p JOIN version v ON v.publication = p.id
                AND v.number = (SELECT max(number) FROM version WHERE publication = p.id)
             WHERE p.author = $1 ORDER BY v.id DESC",
        &values![me.id],
        |row| {
            Ok(Mine {
                code: row.get(0)?,
                kind: row.get::<Word<Kind>>(1)?.0,
                title: row.get(2)?,
                listed: row.get(3)?,
                pack_id: row.get(4)?,
                number: row.get(5)?,
                state: row.get::<Word<State>>(6)?.0,
                reason: row.get(7)?,
                visible: row.get(8)?,
                version: row.get(9)?,
                summary: row.get(10)?,
                images: Vec::new(),
                sheet: None,
            })
        },
    )?;
    for mine in &mut publications {
        mine.images = images_of(db, mine.version)?;
        mine.sheet = mods::sheet(db, mine.version)?;
    }
    let to_review = if me.reviews() {
        db.one(
            "SELECT (SELECT count(*) FROM version v JOIN publication p ON p.id = v.publication
                WHERE v.state = 'pending' AND (p.author <> $1 OR $2))
             + (SELECT count(*) FROM report WHERE upheld IS NULL AND author <> $1)",
            &values![me.id, me.role == Role::Admin],
            |row| row.get(0),
        )?
    } else {
        0
    };
    let (name, bio, is_public, unseen, Word(role), second_factor) = db.one(
        "SELECT name, bio, is_public,
            (SELECT count(*) FROM notification WHERE account = $1 AND NOT seen), role,
            second IS NOT NULL
         FROM account WHERE id = $1",
        &values![me.id],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get::<Word<Role>>(4)?,
                row.get(5)?,
            ))
        },
    )?;
    Ok(Me {
        handle: me.handle.clone(),
        name,
        bio,
        is_public,
        role,
        second_factor,
        locked: me.locked,
        trusted: me.sends_code(),
        unseen,
        to_review,
        friends: lines(
            db,
            &format!("{friends} WHERE $1 IN (f.asker, f.asked) AND f.accepted ORDER BY a.name"),
            &values![me.id],
        )?,
        asking: lines(
            db,
            &format!("{friends} WHERE f.asked = $1 AND NOT f.accepted"),
            &values![me.id],
        )?,
        asked: lines(
            db,
            &format!("{friends} WHERE f.asker = $1 AND NOT f.accepted"),
            &values![me.id],
        )?,
        following: lines(
            db,
            "SELECT a.handle, a.name FROM follow f JOIN account a ON a.id = f.followed
             WHERE f.follower = $1 AND a.suspended IS NULL ORDER BY a.name",
            &values![me.id],
        )?,
        blocked: lines(
            db,
            "SELECT a.handle, a.name FROM block b JOIN account a ON a.id = b.blocked
             WHERE b.blocker = $1 ORDER BY a.name",
            &values![me.id],
        )?,
        publications,
    })
}

pub fn edit(db: &Db, me: &Account, name: &str, bio: &str, is_public: bool) -> Outcome<Reply> {
    db.execute(
        "UPDATE account SET name = $2, bio = $3, is_public = $4 WHERE id = $1",
        &values![
            me.id,
            text(name, 1..=40, false)?,
            text(bio, 0..=500, true)?,
            is_public
        ],
    )?;
    Ok(Reply::Done)
}

pub fn follow(db: &Db, me: &Account, handle: &str, on: bool) -> Outcome<Reply> {
    let other = other_person(db, me, handle)?;
    if on {
        require(!blocks(db, me.id, other)?, Refusal::Blocked)?;
        let added = db.execute(
            "INSERT INTO follow VALUES ($1, $2) ON CONFLICT DO NOTHING",
            &values![me.id, other],
        )?;
        if added == 1 {
            tell(db, me, other, News::Followed)?;
        }
    } else {
        db.execute(
            "DELETE FROM follow WHERE follower = $1 AND followed = $2",
            &values![me.id, other],
        )?;
    }
    Ok(Reply::Done)
}

pub fn befriend(db: &Db, me: &Account, handle: &str, on: bool) -> Outcome<Reply> {
    let other = other_person(db, me, handle)?;
    if !on {
        part(db, me.id, other)?;
        return Ok(Reply::Done);
    }
    require(!blocks(db, me.id, other)?, Refusal::Blocked)?;
    match friendship(db, me.id, other)? {
        Friendship::None => {
            db.execute(
                "INSERT INTO friendship (asker, asked) VALUES ($1, $2)",
                &values![me.id, other],
            )?;
            tell(db, me, other, News::FriendAsked)?;
        }
        Friendship::Asking => {
            db.execute(
                "UPDATE friendship SET accepted = true WHERE asker = $1 AND asked = $2",
                &values![other, me.id],
            )?;
            tell(db, me, other, News::FriendAccepted)?;
        }
        Friendship::Asked | Friendship::Friends => {}
    }
    Ok(Reply::Done)
}

fn part(db: &Db, one: i64, other: i64) -> Outcome<()> {
    db.execute(
        "DELETE FROM friendship WHERE (asker = $1 AND asked = $2) OR (asker = $2 AND asked = $1)",
        &values![one, other],
    )?;
    Ok(())
}

pub fn block(db: &Db, me: &Account, handle: &str, on: bool) -> Outcome<Reply> {
    let other = other_person(db, me, handle)?;
    if on {
        db.execute(
            "INSERT INTO block VALUES ($1, $2) ON CONFLICT DO NOTHING",
            &values![me.id, other],
        )?;
        part(db, me.id, other)?;
        db.execute(
            "DELETE FROM follow WHERE (follower = $1 AND followed = $2)
             OR (follower = $2 AND followed = $1)",
            &values![me.id, other],
        )?;
        db.execute(
            "DELETE FROM notification WHERE account = $1 AND actor = $2",
            &values![me.id, other],
        )?;
    } else {
        db.execute(
            "DELETE FROM block WHERE blocker = $1 AND blocked = $2",
            &values![me.id, other],
        )?;
    }
    Ok(Reply::Done)
}

fn tell(db: &Db, me: &Account, other: i64, news: News) -> Outcome<()> {
    let notice = Notice {
        news,
        actor: Some(me.id),
        publication: None,
        text: "",
    };
    notify(db, other, &notice)
}

/// Once shown, they are seen.
pub fn notifications(db: &Db, me: &Account) -> Outcome<Vec<Notification>> {
    let list = db.all(
        "SELECT n.id, n.news, a.handle, a.name, p.code,
                (SELECT title FROM version WHERE publication = p.id ORDER BY number DESC LIMIT 1),
                n.text, n.at, n.seen
             FROM notification n LEFT JOIN account a ON a.id = n.actor
             LEFT JOIN publication p ON p.id = n.publication
             WHERE n.account = $1 ORDER BY n.id DESC LIMIT 100",
        &values![me.id],
        |row| {
            let actor: Option<String> = row.get(2)?;
            let actor = actor.is_some().then(|| person_line(row, 2)).transpose()?;
            Ok(Notification {
                id: row.get(0)?,
                news: row.get::<Word<News>>(1)?.0,
                actor,
                code: row.get(4)?,
                title: row.get(5)?,
                text: row.get(6)?,
                at: row.get(7)?,
                seen: row.get(8)?,
            })
        },
    )?;
    db.execute(
        "UPDATE notification SET seen = true WHERE account = $1",
        &values![me.id],
    )?;
    Ok(list)
}
