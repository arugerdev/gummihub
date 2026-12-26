//! Decisions about what is published. Only an administrator can decide about their own, and each
//! one is recorded.

use crate::db::{Db, Row, Word, values};
use gummi_community::{
    Call, Kind, News, Reason, RecordLine, Refusal, Reply, ReportLine, Role, State, Subject,
    Waiting, read_code,
};

use crate::check::text;
use crate::community::{
    Account, Notice, Outcome, end_sessions, notify, now, other, refuse, require, write_record,
};
use crate::mods;
use crate::people::other_person;
use crate::publications::{find, images_of, pack_mods, person_line, tell_interested};

fn reason_of(reason: &str) -> Outcome<String> {
    require(!reason.trim().is_empty(), Refusal::ReasonNeeded)?;
    Ok(text(reason, 1..=500, true)?)
}

/// What only a reviewer or an administrator can ask for.
pub fn review(db: &Db, me: &Account, call: Call) -> Outcome<Reply> {
    match call {
        Call::Queue => queue(db, me).map(Reply::Queue),
        Call::Decide {
            version,
            approve,
            reason,
            checked,
        } => decide(db, me, version, approve, &reason, checked),
        Call::Reports => reports(db, me).map(Reply::Reports),
        Call::Resolve { id, upheld, note } => resolve(db, me, id, upheld, &note),
        Call::Suspend { handle, reason } => suspend(db, me, &handle, reason.as_deref()),
        Call::CreateChallenge { title, body, days } => {
            require((1..=365).contains(&days), Refusal::BadRequest)?;
            let title = text(&title, 1..=80, false)?;
            db.execute(
                "INSERT INTO challenge (title, body, ends_at, created_at) VALUES ($1, $2, $3, $4)",
                &values![
                    &title,
                    text(&body, 1..=2000, true)?,
                    now() + i64::from(days) * 24 * 3600,
                    now()
                ],
            )?;
            write_record(db, &me.handle, "createChallenge", &title, "")?;
            Ok(Reply::Done)
        }
        Call::CloseChallenge { id } => {
            let title: Option<String> = db.first(
                "UPDATE challenge SET ends_at = $2 WHERE id = $1 AND ends_at > $2
                     RETURNING title",
                &values![id, now()],
                |row| row.get(0),
            )?;
            let title = title.ok_or(Refusal::ChallengeClosed)?;
            write_record(db, &me.handle, "closeChallenge", &title, "")?;
            Ok(Reply::Done)
        }
        Call::SetRole { handle, role } => {
            require(me.role == Role::Admin, Refusal::NotAllowed)?;
            let other = other_person(db, me, &handle)?;
            db.execute(
                "UPDATE account SET role = $2 WHERE id = $1",
                &values![other, Word(role)],
            )?;
            write_record(db, &me.handle, "setRole", &handle, Word(role))?;
            Ok(Reply::Done)
        }
        Call::Trust { handle, on } => {
            require(me.role == Role::Admin, Refusal::NotAllowed)?;
            let other = other_person(db, me, &handle)?;
            db.execute(
                "UPDATE account SET trusted = $2 WHERE id = $1",
                &values![other, on],
            )?;
            let action = if on { "trust" } else { "distrust" };
            write_record(db, &me.handle, action, &handle, "")?;
            Ok(Reply::Done)
        }
        Call::EndRecall { code } => {
            let code = read_code(&code).ok_or(Refusal::NotFound)?;
            let gone = db.execute("DELETE FROM recall WHERE code = $1", &values![&code])?;
            require(gone > 0, Refusal::NotFound)?;
            write_record(db, &me.handle, "endRecall", &code, "")?;
            Ok(Reply::Done)
        }
        Call::Record => {
            require(me.role == Role::Admin, Refusal::NotAllowed)?;
            record(db).map(Reply::Record)
        }
        _ => refuse(Refusal::BadRequest),
    }
}

fn queue(db: &Db, me: &Account) -> Outcome<Vec<Waiting>> {
    let waiting = db.all(
        "SELECT v.id, v.number, p.code, p.kind, v.title, v.summary, v.notes, a.handle, a.name,
            v.sent_at, v.pack, c.id, c.title, p.listed, p.author
         FROM version v JOIN publication p ON p.id = v.publication
         JOIN account a ON a.id = p.author AND a.suspended IS NULL
         LEFT JOIN challenge c ON c.id = p.challenge
         WHERE v.state = 'pending' ORDER BY v.id LIMIT 50",
        &[],
        |row| {
            let challenge: Option<i64> = row.get(11)?;
            let title: Option<String> = row.get(12)?;
            let pack: Option<String> = row.get(10)?;
            let waiting = Waiting {
                version: row.get(0)?,
                number: row.get(1)?,
                code: row.get(2)?,
                kind: row.get::<Word<Kind>>(3)?.0,
                title: row.get(4)?,
                summary: row.get(5)?,
                notes: row.get(6)?,
                author: person_line(row, 7)?,
                at: row.get(9)?,
                images: Vec::new(),
                mods: Vec::new(),
                challenge: challenge.zip(title),
                listed: row.get(13)?,
                mine: row.get::<i64>(14)? == me.id,
                sheet: None,
                refused_before: false,
            };
            Ok((waiting, pack))
        },
    )?;
    waiting
        .into_iter()
        .map(|(mut waiting, pack)| {
            waiting.images = images_of(db, waiting.version)?;
            waiting.mods = pack_mods(db, waiting.kind, pack.as_deref())?;
            waiting.sheet = mods::sheet(db, waiting.version)?;
            waiting.refused_before = mods::was_refused(db, waiting.version)?;
            Ok(waiting)
        })
        .collect()
}

fn decide(
    db: &Db,
    me: &Account,
    version: i64,
    approve: bool,
    reason: &str,
    checked: bool,
) -> Outcome<Reply> {
    let found: Option<(i64, i64, String, i64, String, bool, bool)> = db.first(
        "SELECT p.id, p.author, p.code, v.number, v.state, p.listed, p.kind = 'mod'
             FROM version v JOIN publication p ON p.id = v.publication WHERE v.id = $1",
        &values![version],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
            ))
        },
    )?;
    let Some((publication, author, code, number, state, listed, is_mod)) = found else {
        return refuse(Refusal::NotFound);
    };
    let own = author == me.id;
    require(!own || me.role == Role::Admin, Refusal::OwnContent)?;
    require(state == "pending", Refusal::AlreadyDecided)?;
    require(!approve || !is_mod || checked, Refusal::NotChecked)?;
    let reason = if approve {
        None
    } else {
        Some(reason_of(reason)?)
    };
    let (state, news, action) = if approve {
        (
            State::Approved,
            News::Approved,
            if own { "approveOwn" } else { "approve" },
        )
    } else {
        (State::Rejected, News::Rejected, "reject")
    };
    db.execute(
        "UPDATE version SET state = $2, reason = $3, decided_at = $4, closed_at = $4 WHERE id = $1",
        &values![version, Word(state), &reason, now()],
    )?;
    let note = reason.unwrap_or_default();
    let notice = Notice {
        news,
        actor: None,
        publication: Some(publication),
        text: &note,
    };
    notify(db, author, &notice)?;
    if approve {
        tell_interested(
            db,
            publication,
            News::Published,
            &number.to_string(),
            listed,
        )?;
    }
    let subject = format!("{code} v{number}");
    write_record(db, &me.handle, action, &subject, note)?;
    Ok(Reply::Done)
}

/// Its author without giving explanations, or a reviewer with them.
pub fn withdraw(
    db: &Db,
    me: &Account,
    code: &str,
    version: Option<i64>,
    reason: &str,
    urgent: bool,
) -> Outcome<Reply> {
    let (publication, author) = find(db, code)?;
    let code = read_code(code).unwrap_or_default();
    let own = author == me.id;
    require(own || me.reviews(), Refusal::NotFound)?;
    require(!urgent || me.reviews(), Refusal::NotAllowed)?;
    let explained = !own || urgent;
    let reason = explained.then(|| reason_of(reason)).transpose()?;
    let recalled = match &reason {
        Some(reason) if urgent => mods::recall(db, publication, version, reason)?,
        _ => 0,
    };
    let was_visible = is_visible(db, publication)?;
    let changed = db.execute(
        "UPDATE version SET state = 'withdrawn', reason = $3,
            decided_at = coalesce(decided_at, $4), closed_at = $4
         WHERE publication = $1 AND state IN ('approved', 'pending')
            AND ($2::int8 IS NULL OR id = $2)",
        &values![publication, version, &reason, now()],
    )?;
    let left = if own {
        mods::discard(db, me.id, version)?
    } else {
        0
    };
    require(changed + recalled + left > 0, Refusal::AlreadyDecided)?;
    let note = reason.unwrap_or_default();
    if was_visible && !is_visible(db, publication)? {
        tell_interested(db, publication, News::NoLongerAvailable, &note, false)?;
    }
    if explained {
        let notice = Notice {
            news: News::Withdrawn,
            actor: None,
            publication: Some(publication),
            text: &note,
        };
        notify(db, author, &notice)?;
        let subject = match version {
            Some(id) => {
                let query = "SELECT number FROM version WHERE id = $1";
                let number: i64 = db.one(query, &values![id], |row| row.get(0))?;
                format!("{code} v{number}")
            }
            None => code,
        };
        let action = if urgent { "recall" } else { "withdraw" };
        write_record(db, &me.handle, action, &subject, note)?;
    }
    Ok(Reply::Done)
}

fn is_visible(db: &Db, publication: i64) -> Outcome<bool> {
    db.exists(
        "SELECT 1 FROM version WHERE publication = $1 AND state = 'approved'",
        &values![publication],
    )
}

pub fn remove_comment(db: &Db, me: &Account, id: i64, reason: &str) -> Outcome<Reply> {
    let found: Option<(i64, i64, String)> = db.first(
        "SELECT c.author, p.id, p.code FROM comment c JOIN publication p
             ON p.id = c.publication WHERE c.id = $1 AND c.removed IS NULL",
        &values![id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let Some((author, publication, code)) = found else {
        return refuse(Refusal::NotFound);
    };
    if author == me.id {
        db.execute("DELETE FROM comment WHERE id = $1", &values![id])?;
        return Ok(Reply::Done);
    }
    require(me.reviews(), Refusal::NotAllowed)?;
    let reason = reason_of(reason)?;
    db.execute(
        "UPDATE comment SET removed = $2, removed_at = $3 WHERE id = $1",
        &values![id, &reason, now()],
    )?;
    let notice = Notice {
        news: News::CommentRemoved,
        actor: None,
        publication: Some(publication),
        text: &reason,
    };
    notify(db, author, &notice)?;
    let subject = format!("{code} #{id}");
    write_record(db, &me.handle, "removeComment", &subject, &reason)?;
    Ok(Reply::Done)
}

pub fn report(
    db: &Db,
    me: &Account,
    subject: &Subject,
    reason: Reason,
    body: &str,
) -> Outcome<Reply> {
    let body = text(body, 0..=1000, true)?;
    let shape = |row: &Row<'_>| Ok((row.get(0)?, row.get(1)?, row.get(2)?));
    // Whatever way it was written, so that it cannot be reported twice.
    let (subject, found): (_, Option<(i64, String, Option<String>)>) = match subject {
        Subject::Publication { code } => {
            let code = read_code(code).ok_or(Refusal::NotFound)?;
            let found = db.first(
                "SELECT p.author, v.title, p.code FROM publication p JOIN version v
                 ON v.publication = p.id WHERE p.code = $1 AND v.state = 'approved'
                 ORDER BY v.number DESC LIMIT 1",
                &values![&code],
                shape,
            );
            (Subject::Publication { code }, found?)
        }
        Subject::Comment { id } => {
            let found = db.first(
                "SELECT c.author, c.body, p.code FROM comment c JOIN publication p
                 ON p.id = c.publication WHERE c.id = $1 AND c.removed IS NULL",
                &values![id],
                shape,
            );
            (Subject::Comment { id: *id }, found?)
        }
        Subject::Person { handle } => {
            let found = db.first(
                "SELECT id, name || chr(10) || bio, NULL::text FROM account
                 WHERE handle = $1 AND suspended IS NULL",
                &values![handle],
                shape,
            );
            (
                Subject::Person {
                    handle: handle.clone(),
                },
                found?,
            )
        }
    };
    let (author, about, code) = found.ok_or(Refusal::NotFound)?;
    require(author != me.id, Refusal::OwnContent)?;
    db.execute(
        "INSERT INTO report (subject, about, author, code, reporter, reason, body, at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) ON CONFLICT DO NOTHING",
        &values![
            Word(subject),
            about,
            author,
            code,
            me.id,
            Word(reason),
            body,
            now()
        ],
    )?;
    Ok(Reply::Done)
}

/// Who is reported is not told, and does not see it even if they review.
fn reports(db: &Db, me: &Account) -> Outcome<Vec<ReportLine>> {
    let reports = db.all(
        "SELECT r.id, r.subject, r.about, a.handle, a.name, r.code, o.handle, o.name, r.reason,
            r.body, r.at
         FROM report r JOIN account a ON a.id = r.author JOIN account o ON o.id = r.reporter
         WHERE r.upheld IS NULL AND r.author <> $1 ORDER BY r.id LIMIT 100",
        &values![me.id],
        |row| {
            Ok(ReportLine {
                id: row.get(0)?,
                subject: row.get::<Word<Subject>>(1)?.0,
                about: row.get(2)?,
                author: person_line(row, 3)?,
                code: row.get(5)?,
                reporter: person_line(row, 6)?,
                reason: row.get::<Word<Reason>>(8)?.0,
                body: row.get(9)?,
                at: row.get(10)?,
            })
        },
    )?;
    Ok(reports)
}

fn resolve(db: &Db, me: &Account, id: i64, upheld: bool, note: &str) -> Outcome<Reply> {
    let note = text(note, 0..=500, true)?;
    let found: Option<(i64, String)> = db.first(
        "UPDATE report SET upheld = $2
             WHERE id = $1 AND upheld IS NULL AND author <> $3 AND reporter <> $3
             RETURNING reporter, subject",
        &values![id, upheld, me.id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let (reporter, subject) = found.ok_or(Refusal::AlreadyDecided)?;
    let subject = match serde_json::from_str(&subject).map_err(other)? {
        Subject::Publication { code } => code,
        Subject::Comment { id } => format!("#{id}"),
        Subject::Person { handle } => handle,
    };
    let news = if upheld {
        News::ReportUpheld
    } else {
        News::ReportDismissed
    };
    let notice = Notice {
        news,
        actor: None,
        publication: None,
        text: &note,
    };
    notify(db, reporter, &notice)?;
    let action = if upheld {
        "upholdReport"
    } else {
        "dismissReport"
    };
    write_record(db, &me.handle, action, &subject, note)?;
    Ok(Reply::Done)
}

fn suspend(db: &Db, me: &Account, handle: &str, reason: Option<&str>) -> Outcome<Reply> {
    require(handle != me.handle, Refusal::OwnContent)?;
    let found: Option<(i64, Word<Role>)> = db.first(
        "SELECT id, role FROM account WHERE handle = $1",
        &values![handle],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let (account, Word(role)) = found.ok_or(Refusal::NotFound)?;
    require(
        role < me.role || me.role == Role::Admin,
        Refusal::NotAllowed,
    )?;
    let reason = reason.map(reason_of).transpose()?;
    db.execute(
        "UPDATE account SET suspended = $2 WHERE id = $1",
        &values![account, &reason],
    )?;
    end_sessions(db, account)?;
    let action = if reason.is_some() {
        "suspend"
    } else {
        "restore"
    };
    write_record(db, &me.handle, action, handle, reason.unwrap_or_default())?;
    Ok(Reply::Done)
}

fn record(db: &Db) -> Outcome<Vec<RecordLine>> {
    let lines = db.all(
        "SELECT id, actor, action, subject, note, at FROM record ORDER BY id DESC LIMIT 200",
        &[],
        |row| {
            Ok(RecordLine {
                id: row.get(0)?,
                actor: row.get(1)?,
                action: row.get(2)?,
                subject: row.get(3)?,
                note: row.get(4)?,
                at: row.get(5)?,
            })
        },
    )?;
    Ok(lines)
}
