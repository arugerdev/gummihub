//! What people publish. Whoever is not its author or a reviewer only gets what was approved.

use gummi_community::{
    Browse, Challenge, Comment, Item, Kind, News, Order, PAGE, PackMod, Page, PersonLine,
    Publication, Refusal, Reply, State, Submission, VersionLine, read_code,
};
use gummi_core::Provider;
use gummi_packages::Pack;

use crate::check::{fold, text};
use crate::community::{
    Account, Notice, Outcome, Room, Viewer, count_waiting, game_of, notify, now, other, parse_pack,
    random_code, random_id, refuse, require,
};
use crate::db::{Db, Row, Value, Word, values};
use crate::mods::{self, Prepared};

/// The same as in the name of a GummiPack.
const MAX_TITLE: usize = 60;
const MAX_COMMENTS: u32 = 200;

/// Each publication with the last of its versions that was approved, if it can be seen.
const ITEMS: &str = "
    SELECT p.code, p.kind, v.title, v.summary, a.handle, a.name,
        (SELECT id FROM image WHERE version = v.id ORDER BY position LIMIT 1),
        v.mods, v.build, v.decided_at,
        (SELECT avg(stars)::float8 FROM rating WHERE publication = p.id) AS stars,
        (SELECT count(*) FROM rating WHERE publication = p.id),
        (SELECT count(*) FROM usage WHERE publication = p.id) AS users,
        (SELECT count(*) FROM favourite WHERE publication = p.id),
        v.number, s.label, CASE WHEN s.file IS NOT NULL THEN s.size END,
        p.id, v.id, p.author
    FROM publication p
    JOIN version v ON v.publication = p.id AND v.number = (
        SELECT max(number) FROM version WHERE publication = p.id AND state = 'approved')
    JOIN account a ON a.id = p.author AND a.suspended IS NULL
    LEFT JOIN sheet s ON s.version = v.id
    WHERE true";

fn item(row: &Row<'_>) -> Outcome<Item> {
    Ok(Item {
        code: row.get(0)?,
        kind: row.get::<Word<Kind>>(1)?.0,
        title: row.get(2)?,
        summary: row.get(3)?,
        author: PersonLine {
            handle: row.get(4)?,
            name: row.get(5)?,
        },
        image: row.get(6)?,
        mods: row.get(7)?,
        build: row.get(8)?,
        published_at: row.get(9)?,
        rating: row.get(10)?,
        ratings: row.get(11)?,
        users: row.get(12)?,
        favourites: row.get(13)?,
        number: row.get(14)?,
        label: row.get(15)?,
        size: row.get::<Option<i64>>(16)?.map(i64::unsigned_abs),
    })
}

pub fn person_line(row: &Row<'_>, first: usize) -> Outcome<PersonLine> {
    Ok(PersonLine {
        handle: row.get(first)?,
        name: row.get(first + 1)?,
    })
}

/// To look for a text as it is with LIKE.
pub fn pattern(word: &str) -> String {
    let mut pattern = String::from("%");
    for letter in fold(word).chars() {
        if "%_\\".contains(letter) {
            pattern.push('\\');
        }
        pattern.push(letter);
    }
    pattern + "%"
}

pub fn browse(db: &Db, viewer: Viewer<'_>, wanted: Browse) -> Outcome<Page> {
    let mut query = ITEMS.to_owned();
    let mut values: Vec<Value> = Vec::new();
    let mut filter = |clause: &str, value: Value| {
        values.push(value);
        let place = format!("${}", values.len());
        query.push_str(" AND ");
        query.push_str(&clause.replace("??", &place));
    };
    let me = viewer.map(|account| account.id);
    filter("p.kind = ??", Word(wanted.kind).into());
    filter(
        "p.game = ??",
        game_of(wanted.game.as_deref())?.code().into(),
    );
    if wanted.favourites || wanted.following {
        require(me.is_some(), Refusal::SignInNeeded)?;
    }
    let me = me.unwrap_or(0);
    if wanted.favourites {
        // Who has it there already had the code.
        filter(
            "p.id IN (SELECT publication FROM favourite WHERE account = ??)",
            me.into(),
        );
    } else {
        filter("p.listed = ??", true.into());
    }
    if wanted.following {
        filter(
            "p.author IN (SELECT followed FROM follow WHERE follower = ??)",
            me.into(),
        );
    }
    filter(
        "p.author NOT IN (SELECT blocked FROM block WHERE blocker = ??)",
        me.into(),
    );
    for word in wanted.words.split_whitespace().take(8) {
        filter(
            "v.search || ' ' || a.handle || ' ' || lower(a.name) LIKE ?? ESCAPE '\\'",
            Value::Text(pattern(word)),
        );
    }
    if let Some(build) = wanted.build {
        filter("v.build = ??", Value::Text(build));
    }
    if let Some(author) = wanted.author {
        filter("a.handle = ??", Value::Text(author));
    }
    if let Some(challenge) = wanted.challenge {
        filter("p.challenge = ??", challenge.into());
    }
    let skipped = i64::from(wanted.page) * PAGE as i64;
    let order = match wanted.order {
        Order::Recent => "v.decided_at DESC",
        Order::Rated => "stars DESC NULLS LAST, v.decided_at DESC",
        Order::Used => "users DESC, v.decided_at DESC",
    };
    query.push_str(&format!(
        " ORDER BY {order}, p.id DESC LIMIT {} OFFSET {skipped}",
        PAGE + 1
    ));
    let mut items = db.all(&query, &values, item)?;
    let more = items.len() > PAGE;
    items.truncate(PAGE);
    Ok(Page { items, more })
}

/// One that the viewer can see, with its identifier, the one of its version and its author.
fn visible(db: &Db, code: &str) -> Outcome<(Item, i64, i64, i64)> {
    let code = read_code(code).ok_or(Refusal::NotFound)?;
    let found = db.first(&format!("{ITEMS} AND p.code = $1"), &values![code], |row| {
        Ok((item(row)?, row.get(17)?, row.get(18)?, row.get(19)?))
    })?;
    Ok(found.ok_or(Refusal::NotFound)?)
}

pub fn publication(db: &Db, viewer: Viewer<'_>, code: &str) -> Outcome<Publication> {
    let (item, id, version, author) = visible(db, code)?;
    let me = viewer.map_or(0, |account| account.id);
    let inside = me == author || viewer.is_some_and(Account::reviews);
    let (listed, challenge, notes, pack) = db.one(
        "SELECT p.listed, c.id, c.title, v.notes, v.pack FROM publication p
         JOIN version v ON v.id = $2 LEFT JOIN challenge c ON c.id = p.challenge
         WHERE p.id = $1",
        &values![id, version],
        |row| {
            let challenge: Option<i64> = row.get(1)?;
            let title: Option<String> = row.get(2)?;
            let pack: Option<String> = row.get(4)?;
            Ok((row.get(0)?, challenge.zip(title), row.get(3)?, pack))
        },
    )?;
    let versions = db.all(
        "SELECT id, number, state, notes, reason, coalesce(decided_at, sent_at),
                (SELECT label FROM sheet WHERE version = version.id) FROM version
             WHERE publication = $1 AND (state = 'approved' OR $2) ORDER BY number DESC",
        &values![id, inside],
        |row| {
            Ok(VersionLine {
                id: row.get(0)?,
                number: row.get(1)?,
                state: row.get::<Word<State>>(2)?.0,
                notes: row.get(3)?,
                reason: row.get(4)?,
                at: row.get(5)?,
                label: row.get(6)?,
            })
        },
    )?;
    let comments = db.all(
        "SELECT c.id, a.handle, a.name, c.body, c.at, c.author FROM comment c
             JOIN account a ON a.id = c.author AND a.suspended IS NULL
             WHERE c.publication = $1 AND c.removed IS NULL
               AND c.author NOT IN (SELECT blocked FROM block WHERE blocker = $2)
             ORDER BY c.id DESC LIMIT $3",
        &values![id, me, MAX_COMMENTS],
        |row| {
            Ok(Comment {
                id: row.get(0)?,
                author: person_line(row, 1)?,
                body: row.get(3)?,
                at: row.get(4)?,
                mine: row.get::<i64>(5)? == me,
            })
        },
    )?;
    let marked = |table: &str| {
        let query = format!("SELECT 1 FROM {table} WHERE publication = $1 AND account = $2");
        db.exists(&query, &values![id, me])
    };
    let stars = db.first(
        "SELECT stars FROM rating WHERE publication = $1 AND account = $2",
        &values![id, me],
        |row| row.get(0),
    )?;
    Ok(Publication {
        mods: pack_mods(db, item.kind, pack.as_deref())?,
        listed,
        notes,
        challenge,
        images: images_of(db, version)?,
        sheet: mods::sheet(db, version)?,
        versions,
        comments,
        mine: me == author,
        favourite: marked("favourite")?,
        uses: marked("usage")?,
        stars,
        item,
    })
}

pub fn images_of(db: &Db, version: i64) -> Outcome<Vec<i64>> {
    let images = db.all(
        "SELECT id FROM image WHERE version = $1 ORDER BY position",
        &values![version],
        |row| row.get(0),
    )?;
    Ok(images)
}

pub fn pack(db: &Db, code: &str) -> Outcome<String> {
    let (_, _, version, _) = visible(db, code)?;
    let pack: Option<String> = db.one(
        "SELECT pack FROM version WHERE id = $1",
        &values![version],
        |row| row.get(0),
    )?;
    let pack = read_pack(db, &pack.ok_or(Refusal::NotFound)?)?;
    pack.to_json().map_err(other)
}

/// What is kept is what its author sent. Which of its mods are in the network is known each
/// time that it is asked for.
fn read_pack(db: &Db, text: &str) -> Outcome<Pack> {
    let mut pack = parse_pack(text).map_err(other)?;
    mods::place(db, &mut pack)?;
    Ok(pack)
}

pub fn pack_mods(db: &Db, kind: Kind, text: Option<&str>) -> Outcome<Vec<PackMod>> {
    let (Kind::Pack, Some(text)) = (kind, text) else {
        return Ok(Vec::new());
    };
    let pack = read_pack(db, text)?;
    let mods = pack.mods.iter().map(|reference| {
        let origin = pack.origins.get(&reference.content.sha256);
        let (code, elsewhere) = match origin {
            Some(origin) if origin.provider() == Provider::Network => {
                (Some(origin.project().to_owned()), None)
            }
            origin => (None, origin),
        };
        PackMod {
            name: reference.name.clone(),
            file: reference.file_name.clone(),
            size: reference.content.size,
            page: elsewhere.map(|origin| origin.page().to_string()),
            downloadable: origin.is_some_and(|origin| origin.release().is_some()),
            code,
        }
    });
    Ok(mods.collect())
}

/// Where it is in the store, if they can see it.
pub fn image(db: &Db, viewer: Viewer<'_>, id: i64) -> Outcome<String> {
    let me = viewer.map_or(0, |account| account.id);
    let allowed = db.exists(
        "SELECT 1 FROM image i JOIN version v ON v.id = i.version
             JOIN publication p ON p.id = v.publication JOIN account a ON a.id = p.author
             WHERE i.id = $1 AND (
                (v.state = 'approved' AND a.suspended IS NULL) OR p.author = $2 OR $3)",
        &values![id, me, viewer.is_some_and(Account::reviews)],
    )?;
    require(allowed, Refusal::NotFound)?;
    Ok(format!("images/{id}"))
}

/// One that is being published, already with its place in the store.
pub struct Picture {
    pub id: i64,
    pub sha256: Vec<u8>,
    pub bytes: Vec<u8>,
}

impl Picture {
    pub fn key(&self) -> String {
        format!("images/{}", self.id)
    }
}

/// Reserves a place for them, if there is room. If they are not published, they will be deleted.
/// Mods leave a quarter of it for what is not one.
pub fn make_room(db: &Db, pictures: &[Picture], file: u64, room: Room) -> Outcome<()> {
    let (images, files, arriving): (i64, i64, i64) = db.one(
        "SELECT (SELECT coalesce(sum(size), 0)::int8 FROM image),
            (SELECT coalesce(sum(size), 0)::int8 FROM sheet WHERE file IS NOT NULL),
            (SELECT coalesce(sum(size), 0)::int8 FROM sheet
                WHERE file IS NOT NULL AND report IS NULL)",
        &[],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let new: usize = pictures.iter().map(|picture| picture.bytes.len()).sum();
    let with = |files: i64| files.saturating_add(i64::try_from(file).unwrap_or(i64::MAX));
    let here = with(if room.mods.is_some() { arriving } else { files });
    let all = here.saturating_add(images + new as i64);
    let fits = all <= room.all && (file == 0 || here <= room.all / 4 * 3);
    let fits_apart = room
        .mods
        .is_none_or(|limit| file == 0 || with(files) <= limit);
    require(fits && fits_apart, Refusal::NoRoom)?;
    for picture in pictures {
        db.execute(
            "INSERT INTO leftover VALUES ($1, $2)",
            &values![picture.key(), now() + 3600],
        )?;
    }
    Ok(())
}

pub struct Submitted {
    pub code: String,
    pub version: i64,
    /// The name that the file that it waits for has in the store.
    pub file: Option<i64>,
}

pub fn submit(
    db: &Db,
    me: &Account,
    submission: Submission,
    pictures: &[Picture],
) -> Outcome<Submitted> {
    let title = text(&submission.title, 1..=MAX_TITLE, false)?;
    let summary = text(&submission.summary, 0..=1000, true)?;
    let notes = text(&submission.notes, 0..=1000, true)?;
    if submission.sheet.is_some() {
        // They send one at a time: whatever did not arrive before no longer will.
        mods::discard(db, me.id, None)?;
    }
    count_waiting(db, me.id)?;
    let updated = match (&submission.code, &submission.sheet) {
        (Some(code), Some(_)) => Some(own_mod(db, me, code)?),
        (Some(_), None) => return refuse(Refusal::BadRequest),
        (None, _) => None,
    };
    let sheet = submission.sheet.as_ref();
    let sheet =
        sheet.map(|sheet| mods::prepare(db, me, sheet, updated.as_ref().map(|(id, _)| *id)));
    let sheet = sheet.transpose()?;
    if sheet.is_some() {
        let alone = submission.pack.is_none() && submission.challenge.is_none();
        require(alone, Refusal::BadRequest)?;
    }
    let pack = match &submission.pack {
        Some(pack) => {
            let pack = parse_pack(pack).map_err(|_| Refusal::BadPack)?;
            require(!pack.mods.is_empty(), Refusal::Empty)?;
            require(submission.challenge.is_none(), Refusal::BadRequest)?;
            Some(pack)
        }
        None => {
            require(sheet.is_some() || !pictures.is_empty(), Refusal::Empty)?;
            None
        }
    };
    let game = match &pack {
        Some(pack) => game_of(Some(&pack.game))?,
        None => game_of(submission.game.as_deref())?,
    };
    if let Some(challenge) = submission.challenge {
        let open = db.exists(
            "SELECT 1 FROM challenge WHERE id = $1 AND ends_at > $2",
            &values![challenge, now()],
        )?;
        require(open, Refusal::ChallengeClosed)?;
    }
    let before: Option<(i64, String, i64)> = match &pack {
        Some(pack) => db.first(
            "SELECT id, code, author FROM publication WHERE pack_id = $1",
            &values![&pack.id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?,
        None => updated.map(|(id, code)| (id, code, me.id)),
    };
    let (publication, code) = match before {
        Some((id, code, author)) => {
            require(author == me.id, Refusal::PublishedByAnother)?;
            let waits = db.exists(
                "SELECT 1 FROM version WHERE publication = $1 AND state = 'pending'",
                &values![id],
            )?;
            require(!waits, Refusal::AlreadyWaiting)?;
            db.execute(
                "UPDATE publication SET listed = $2 WHERE id = $1",
                &values![id, submission.listed],
            )?;
            (id, code)
        }
        None => {
            let code = random_code()?;
            let kind = match (&pack, &sheet) {
                (Some(_), _) => Kind::Pack,
                (None, Some(_)) => Kind::Mod,
                (None, None) => Kind::Capture,
            };
            let id = db.one(
                "INSERT INTO publication (code, kind, author, pack_id, challenge, listed, game)
                 VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
                &values![
                    &code,
                    Word(kind),
                    me.id,
                    pack.as_ref().map(|pack| &pack.id),
                    submission.challenge,
                    submission.listed,
                    game.code()
                ],
                |row| row.get(0),
            )?;
            (id, code)
        }
    };
    let mods = pack.as_ref().map_or(&[][..], |pack| &pack.mods);
    let names = mods.iter().map(|reference| reference.name.as_str());
    let words: Vec<_> = [title.as_str(), &summary]
        .into_iter()
        .chain(sheet.as_ref().map(Prepared::words))
        .chain(names)
        .collect();
    let file = sheet.as_ref().is_some_and(Prepared::has_file);
    let file = file.then(random_id).transpose()?;
    let state = if file.is_some() {
        State::Uploading
    } else {
        State::Pending
    };
    // Written again, so nothing that this version does not know gets through unseen.
    let kept = pack.as_ref().map(Pack::to_json).transpose();
    let version: i64 = db.one(
        "INSERT INTO version
            (publication, number, title, summary, notes, pack, mods, build, search, sent_at, state)
         VALUES ($1, 1 + (SELECT coalesce(max(number), 0) FROM version WHERE publication = $1),
            $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING id",
        &values![
            publication,
            &title,
            &summary,
            notes,
            kept.map_err(other)?,
            mods.len(),
            pack.as_ref().and_then(|pack| pack.steam_build.as_ref()),
            fold(&words.join(" ")),
            now(),
            Word(state)
        ],
        |row| row.get(0),
    )?;
    if let Some(sheet) = &sheet {
        mods::insert(db, version, sheet, file)?;
    }
    for (position, picture) in pictures.iter().enumerate() {
        db.execute(
            "INSERT INTO image (id, version, position, size, sha256) VALUES ($1, $2, $3, $4, $5)",
            &values![
                picture.id,
                version,
                position,
                picture.bytes.len(),
                &picture.sha256
            ],
        )?;
        db.execute(
            "DELETE FROM leftover WHERE key = $1",
            &values![picture.key()],
        )?;
    }
    Ok(Submitted {
        code,
        version,
        file,
    })
}

/// One of theirs that they are sending another version of.
fn own_mod(db: &Db, me: &Account, code: &str) -> Outcome<(i64, String)> {
    let query = "SELECT id, code FROM publication WHERE code = $1 AND author = $2 AND kind = 'mod'";
    let found = db.first(query, &values![read_code(code), me.id], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })?;
    Ok(found.ok_or(Refusal::NotFound)?)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Favourite,
    Usage,
}

/// One that `me` can see and whose author has not blocked them.
fn reachable(db: &Db, me: &Account, code: &str) -> Outcome<(Item, i64, i64)> {
    let (item, id, _, author) = visible(db, code)?;
    let blocked = db.exists(
        "SELECT 1 FROM block WHERE blocker = $1 AND blocked = $2",
        &values![author, me.id],
    )?;
    require(!blocked, Refusal::Blocked)?;
    Ok((item, id, author))
}

pub fn mark(db: &Db, me: &Account, code: &str, mark: Mark, on: bool) -> Outcome<Reply> {
    let table = match mark {
        Mark::Favourite => "favourite",
        Mark::Usage => "usage",
    };
    if on {
        let (item, id, author) = reachable(db, me, code)?;
        if mark == Mark::Usage {
            require(author != me.id, Refusal::OwnContent)?;
            require(item.kind == Kind::Pack, Refusal::BadRequest)?;
        }
        db.execute(
            &format!("INSERT INTO {table} VALUES ($1, $2) ON CONFLICT DO NOTHING"),
            &values![id, me.id],
        )?;
    } else {
        // Even if it can no longer be seen.
        db.execute(
            &format!(
                "DELETE FROM {table} WHERE account = $1
                 AND publication = (SELECT id FROM publication WHERE code = $2)"
            ),
            &values![me.id, read_code(code)],
        )?;
    }
    Ok(Reply::Done)
}

pub fn rate(db: &Db, me: &Account, code: &str, stars: Option<u8>) -> Outcome<Reply> {
    let (_, id, author) = reachable(db, me, code)?;
    require(author != me.id, Refusal::OwnContent)?;
    match stars {
        Some(stars) => {
            require((1..=5).contains(&stars), Refusal::BadRequest)?;
            db.execute(
                "INSERT INTO rating VALUES ($1, $2, $3)
                 ON CONFLICT (publication, account) DO UPDATE SET stars = excluded.stars",
                &values![id, me.id, stars],
            )?;
        }
        None => {
            db.execute(
                "DELETE FROM rating WHERE publication = $1 AND account = $2",
                &values![id, me.id],
            )?;
        }
    }
    Ok(Reply::Done)
}

pub fn comment(db: &Db, me: &Account, code: &str, body: &str) -> Outcome<Reply> {
    let (_, id, author) = reachable(db, me, code)?;
    let body = text(body, 1..=1000, true)?;
    db.execute(
        "INSERT INTO comment (publication, author, body, at) VALUES ($1, $2, $3, $4)",
        &values![id, me.id, body, now()],
    )?;
    if author != me.id {
        let notice = Notice {
            news: News::Commented,
            actor: Some(me.id),
            publication: Some(id),
            text: "",
        };
        notify(db, author, &notice)?;
    }
    Ok(Reply::Done)
}

pub fn challenges(db: &Db, viewer: Viewer<'_>) -> Outcome<Vec<Challenge>> {
    let me = viewer.map_or(0, |account| account.id);

    let challenges = db.all(
        "SELECT c.id, c.title, c.body, c.ends_at,
            count(DISTINCT CASE WHEN v.state = 'approved' AND a.suspended IS NULL
                AND p.listed THEN p.id END),
            coalesce(bool_or(p.author = $1 AND v.state IN ('approved', 'pending')), false)
         FROM challenge c LEFT JOIN publication p ON p.challenge = c.id
         LEFT JOIN version v ON v.publication = p.id LEFT JOIN account a ON a.id = p.author
         GROUP BY c.id ORDER BY c.ends_at DESC LIMIT 50",
        &values![me],
        |row| {
            let ends_at = row.get(3)?;
            Ok(Challenge {
                id: row.get(0)?,
                title: row.get(1)?,
                body: row.get(2)?,
                ends_at,
                open: ends_at > now(),
                captures: row.get(4)?,
                taken_part: row.get(5)?,
            })
        },
    )?;
    Ok(challenges)
}

/// Tells whoever uses it or likes it, and also `followers` of its author if they are asked for.
pub fn tell_interested(
    db: &Db,
    publication: i64,
    news: News,
    note: &str,
    followers: bool,
) -> Outcome<()> {
    let accounts: Vec<i64> = db.all(
        "SELECT account FROM favourite WHERE publication = $1
         UNION SELECT account FROM usage WHERE publication = $1
         UNION SELECT f.follower FROM follow f JOIN publication p ON p.author = f.followed
            WHERE p.id = $1 AND $2",
        &values![publication, followers],
        |row| row.get(0),
    )?;
    let author: i64 = db.one(
        "SELECT author FROM publication WHERE id = $1",
        &values![publication],
        |row| row.get(0),
    )?;
    let notice = Notice {
        news,
        actor: Some(author),
        publication: Some(publication),
        text: note,
    };
    for account in accounts.into_iter().filter(|account| *account != author) {
        notify(db, account, &notice)?;
    }
    Ok(())
}

/// The ones of someone that anyone can find.
pub fn by_author(db: &Db, author: &str) -> Outcome<Vec<Item>> {
    let query =
        format!("{ITEMS} AND a.handle = $1 AND p.listed ORDER BY v.decided_at DESC LIMIT 60");
    list(db, &query, author)
}

pub fn favourites_of(db: &Db, handle: &str) -> Outcome<Vec<Item>> {
    let query = format!(
        "{ITEMS} AND p.listed AND p.id IN (SELECT f.publication FROM favourite f
         JOIN account o ON o.id = f.account WHERE o.handle = $1) ORDER BY v.decided_at DESC LIMIT 24"
    );
    list(db, &query, handle)
}

fn list(db: &Db, query: &str, handle: &str) -> Outcome<Vec<Item>> {
    let items = db.all(query, &values![handle], item)?;
    Ok(items)
}

pub fn find(db: &Db, code: &str) -> Outcome<(i64, i64)> {
    let found = db.first(
        "SELECT id, author FROM publication WHERE code = $1",
        &values![read_code(code)],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    match found {
        Some(found) => Ok(found),
        None => refuse(Refusal::NotFound),
    }
}
