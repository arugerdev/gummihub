//! The community: who can do what, and what is kept of it.

use std::time::{SystemTime, UNIX_EPOCH};

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Argon2, Params};
use gummi_community::{
    Access, CODE_LETTERS, Call, CloudChange, CloudItem, CloudLine, News, Refusal, Reply, Role,
    Sent, Session, State, Submission, Upload, is_handle, read_code,
};
use gummi_core::Game;
use gummi_packages::{Pack, PackError};
use sha2::{Digest, Sha256};

use crate::check;
use crate::db::{Db, Pool, Value, Word, values};
use crate::guard::{Act, Guard};
use crate::publications::Picture;
use crate::store::{Given, Store, folder_of};
use crate::{cloud, copies, guard, leaving, moderation, mods, people, publications, second};

/// Applied in order; `progress` says how many have run. Only append to this list.
pub const MIGRATIONS: [&str; 4] = [
    include_str!("schema.sql"),
    include_str!("mods.sql"),
    include_str!("meet.sql"),
    include_str!("games.sql"),
];
/// A pack of any of the games that there is a community of.
pub fn parse_pack(text: &str) -> Result<Pack, PackError> {
    Pack::parse_any(text, &Game::ALL.map(Game::code))
}

/// The game that a request is about. Those who do not say it are from when there was only one.
pub fn game_of(code: Option<&str>) -> Outcome<Game> {
    let game = code.map_or(Some(Game::KingdomHearts3), Game::from_code);
    Ok(game.ok_or(Refusal::BadRequest)?)
}

pub const DAY: i64 = 24 * 3600;
const SESSION_DAYS: i64 = 90;
pub const NEWS_DAYS: i64 = 90;
const MAX_WAITING: u32 = 5;
const PASSWORD: std::ops::RangeInclusive<usize> = 10..=200;
/// The largest integer that JavaScript keeps exact.
const MAX_ID: u64 = (1 << 53) - 1;

#[derive(Debug, thiserror::Error)]
pub enum Trouble {
    #[error("refused: {0:?}")]
    Refused(Refusal),
    #[error("{0}")]
    Other(String),
}

impl From<Refusal> for Trouble {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

pub type Outcome<T> = Result<T, Trouble>;

pub fn refuse<T>(refusal: Refusal) -> Outcome<T> {
    Err(refusal.into())
}

pub fn require(met: bool, otherwise: Refusal) -> Outcome<()> {
    if met { Ok(()) } else { refuse(otherwise) }
}

/// Whoever makes a request with a session.
#[derive(Debug, Clone)]
pub struct Account {
    pub id: i64,
    pub handle: String,
    /// What the session allows: with a role, only what was opened with a second factor counts.
    pub role: Role,
    /// They have a role that this session does not allow.
    pub locked: bool,
    trusted: bool,
    strong: bool,
}

impl Account {
    pub fn reviews(&self) -> bool {
        self.role >= Role::Reviewer
    }

    pub fn sends_code(&self) -> bool {
        self.trusted || self.reviews()
    }
}

/// `None` is someone who has not signed in.
pub type Viewer<'a> = Option<&'a Account>;

pub struct Community {
    pub pool: Pool,
    pub store: Store,
    pub guard: Guard,
    room: Room,
}

/// How many bytes are kept at most.
#[derive(Debug, Clone, Copy)]
pub struct Room {
    /// Of pictures and mods.
    pub all: i64,
    /// Of mods, if they are apart. Then the other one only counts those that are arriving.
    pub mods: Option<i64>,
}

impl Community {
    pub fn open(pool: Pool, store: Store, guard: Guard, room: Room) -> Outcome<Self> {
        pool.change(|db| {
            db.batch(&format!("CREATE SCHEMA IF NOT EXISTS {}", pool.schema))?;
            migrate(db, MIGRATIONS.len())
        })?;
        Ok(Self {
            pool,
            store,
            guard,
            room,
        })
    }

    fn look<T>(&self, work: impl FnOnce(&Db) -> Outcome<T>) -> Outcome<T> {
        self.pool.look(work)
    }

    fn change<T>(&self, work: impl FnOnce(&Db) -> Outcome<T>) -> Outcome<T> {
        self.pool.change(work)
    }

    pub fn spend(&self, act: Act, who: &str) -> Outcome<()> {
        // Refusing is not a failure: what was spent has to be written.
        self.change(|db| match self.guard.spend(db, act, who) {
            Err(Trouble::Refused(refusal)) => Ok(Err(refusal)),
            other => other.map(Ok),
        })??;
        Ok(())
    }

    pub fn viewer(&self, token: Option<&str>) -> Outcome<Option<Account>> {
        let Some(token) = token else { return Ok(None) };
        let found = self.look(|db| {
            db.first(
                "SELECT a.id, a.handle, a.role, s.expires_at, a.trusted, s.strong FROM session s
                 JOIN account a ON a.id = s.account
                 WHERE s.token = $1 AND s.expires_at > $2 AND a.suspended IS NULL",
                &values![digest(token), now()],
                |row| {
                    let role = row.get::<Word<Role>>(2)?.0;
                    let strong: bool = row.get(5)?;
                    let locked = role > Role::Member && !strong;
                    let account = Account {
                        id: row.get(0)?,
                        handle: row.get(1)?,
                        role: if locked { Role::Member } else { role },
                        locked,
                        trusted: row.get(4)?,
                        strong,
                    };
                    Ok((account, row.get::<i64>(3)?))
                },
            )
        })?;
        let Some((account, expires_at)) = found else {
            return refuse(Refusal::SignInNeeded);
        };
        // It lasts for as long as it is used.
        if expires_at < now() + (SESSION_DAYS - 1) * DAY {
            self.change(|db| {
                db.execute(
                    "UPDATE session SET expires_at = $2 WHERE token = $1",
                    &values![digest(token), now() + SESSION_DAYS * DAY],
                )
            })?;
        }
        Ok(Some(account))
    }

    /// Slow on purpose: a password takes a while to check. Never with the database locked.
    pub fn access(&self, access: Access, token: Option<&str>) -> Outcome<Option<Session>> {
        match access {
            Access::Register { handle, password } => {
                require(is_handle(&handle), Refusal::BadHandle)?;
                let password = hash(&password)?;
                let key = random_words(20)?;
                self.change(|db| {
                    leaving::require_free(db, &handle)?;
                    let added = db.first(
                        "INSERT INTO account (handle, name, password, recovery, created_at)
                         VALUES ($1, $1, $2, $3, $4) ON CONFLICT DO NOTHING RETURNING id",
                        &values![handle, password, digest(&key), now()],
                        |row| row.get(0),
                    )?;
                    let account = added.ok_or(Refusal::HandleTaken)?;
                    start_session(db, account, false, Some(key)).map(Some)
                })
            }
            Access::SignIn {
                handle,
                password,
                code,
            } => {
                self.spend(Act::SignIn, &format!("@{handle}"))?;
                let account = self.with_password(&handle, &password)?;
                let strong = self.look(|db| second::is_on(db, account))?;
                if strong {
                    let code = code.ok_or(Refusal::CodeNeeded)?;
                    self.with_code(account, &handle, &code)?;
                }
                self.change(|db| start_session(db, account, strong, None).map(Some))
            }
            Access::Recover {
                handle,
                key,
                password,
            } => {
                self.spend(Act::SignIn, &format!("@{handle}"))?;
                let password = hash(&password)?;
                let next = random_words(20)?;
                let key = key.trim().to_ascii_uppercase();
                self.change(|db| {
                    // With a role the second factor stays: the key alone would give it away.
                    let found = db.first(
                        "UPDATE account SET password = $3, recovery = $4,
                                second = CASE WHEN role <> 'member' THEN second END
                             WHERE handle = $1 AND recovery = $2 AND suspended IS NULL
                             RETURNING id",
                        &values![handle, digest(&key), password, digest(&next)],
                        |row| row.get(0),
                    )?;
                    let Some(account) = found else {
                        return refuse(Refusal::WrongKey);
                    };
                    end_sessions(db, account)?;
                    start_session(db, account, false, Some(next)).map(Some)
                })
            }
            Access::ChangePassword { current, password } => {
                let viewer = self.viewer(token)?.ok_or(Refusal::SignInNeeded)?;
                self.spend(Act::SignIn, &format!("@{}", viewer.handle))?;
                self.with_password(&viewer.handle, &current)?;
                let password = hash(&password)?;
                self.change(|db| {
                    db.execute(
                        "UPDATE account SET password = $2 WHERE id = $1",
                        &values![viewer.id, password],
                    )?;
                    end_sessions(db, viewer.id)?;
                    start_session(db, viewer.id, viewer.strong, None).map(Some)
                })
            }
            Access::BeginSecondFactor { password } => {
                let viewer = self.viewer(token)?.ok_or(Refusal::SignInNeeded)?;
                self.spend(Act::SignIn, &format!("@{}", viewer.handle))?;
                self.with_password(&viewer.handle, &password)?;
                let secret = second::secret(&random()?);
                self.change(|db| second::begin(db, viewer.id, &secret))?;
                let address = second::address(&secret, &viewer.handle);
                Ok(same_session(token, Some(address)))
            }
            Access::ConfirmSecondFactor { code } => {
                let viewer = self.viewer(token)?.ok_or(Refusal::SignInNeeded)?;
                self.spend(Act::Code, &viewer.handle)?;
                self.change(|db| {
                    second::confirm(db, viewer.id, &code)?;
                    note_second(db, &viewer, "addSecond")?;
                    // The others were opened without it.
                    end_sessions(db, viewer.id)?;
                    start_session(db, viewer.id, true, None).map(Some)
                })
            }
            Access::EndSecondFactor { password, code } => {
                let viewer = self.viewer(token)?.ok_or(Refusal::SignInNeeded)?;
                self.spend(Act::SignIn, &format!("@{}", viewer.handle))?;
                self.with_password(&viewer.handle, &password)?;
                self.with_code(viewer.id, &viewer.handle, &code)?;
                self.change(|db| {
                    second::end(db, viewer.id)?;
                    note_second(db, &viewer, "removeSecond")
                })?;
                Ok(same_session(token, None))
            }
            Access::Erase { password } => {
                let viewer = self.viewer(token)?.ok_or(Refusal::SignInNeeded)?;
                self.spend(Act::SignIn, &format!("@{}", viewer.handle))?;
                self.with_password(&viewer.handle, &password)?;
                self.erase(&viewer.handle)?;
                Ok(None)
            }
            Access::SignOut => {
                let token = token.map(digest);
                self.change(|db| {
                    db.execute("DELETE FROM session WHERE token = $1", &values![token])
                })?;
                Ok(None)
            }
        }
    }

    fn with_code(&self, account: i64, handle: &str, code: &str) -> Outcome<()> {
        self.spend(Act::Code, handle)?;
        self.change(|db| second::check(db, account, code))
    }

    fn with_password(&self, handle: &str, password: &str) -> Outcome<i64> {
        let found: Option<(i64, String, bool)> = self.look(|db| {
            db.first(
                "SELECT id, password, suspended IS NOT NULL FROM account WHERE handle = $1",
                &values![handle],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
        })?;
        let Some((account, kept, suspended)) = found else {
            // It takes the same as with one that exists.
            hash("there is no such account")?;
            return refuse(Refusal::WrongPassword);
        };
        let kept = PasswordHash::new(&kept).map_err(other)?;
        let right = password.len() <= 4 * PASSWORD.end()
            && Argon2::default()
                .verify_password(password.as_bytes(), &kept)
                .is_ok();
        require(right, Refusal::WrongPassword)?;
        require(!suspended, Refusal::Suspended)?;
        Ok(account)
    }

    pub fn publish(&self, account: &Account, submission: Submission) -> Outcome<Sent> {
        self.spend(Act::Publish, &account.handle)?;
        let images = check::images(&submission.images)?;
        let picture = |bytes: Vec<u8>| {
            Ok(Picture {
                id: random_id()?,
                sha256: Sha256::digest(&bytes).to_vec(),
                bytes,
            })
        };
        let pictures: Vec<_> = images.into_iter().map(picture).collect::<Outcome<_>>()?;
        let file = submission
            .sheet
            .as_ref()
            .and_then(|sheet| sheet.file.as_ref());
        let size = file.map_or(0, |file| file.size);
        if !pictures.is_empty() || size > 0 {
            self.change(|db| publications::make_room(db, &pictures, size, self.room))?;
        }
        for picture in &pictures {
            self.store.put(&picture.key(), &picture.bytes)?;
        }
        let sent = self.change(|db| publications::submit(db, account, submission, &pictures));
        // With any other failure it may have been written, and the work of each day sees to it.
        if let Err(Trouble::Refused(_)) = sent {
            for picture in &pictures {
                self.store.delete(&picture.key())?;
            }
        }
        let sent = sent?;
        let upload = sent.file.map(|file| Upload {
            version: sent.version,
            address: self.store.place(&mods::incoming(file), size),
        });
        Ok(Sent {
            code: sent.code,
            upload,
        })
    }

    /// How large the file has to be that they said they would send to this server.
    pub fn expects(&self, account: &Account, version: i64) -> Outcome<u64> {
        let arriving = self.look(|db| mods::arriving(db, account, version))?;
        let arriving = arriving.ok_or(Refusal::AlreadyWaiting)?;
        let here = self.store.place("", 0).is_none();
        require(here, Refusal::BadRequest)?;
        Ok(arriving.size)
    }

    /// For when the files are in a folder. In a bucket they do not pass through here.
    pub fn receive(&self, account: &Account, version: i64, bytes: &[u8]) -> Outcome<()> {
        let arriving = self.look(|db| mods::arriving(db, account, version))?;
        let arriving = arriving.ok_or(Refusal::AlreadyWaiting)?;
        self.store.put(&mods::incoming(arriving.file), bytes)
    }

    /// Whoever has sent a file asks for it to be checked. What is refused is not kept.
    pub fn check_file(&self, account: &Account, version: i64) -> Outcome<()> {
        self.spend(Act::Check, &account.handle)?;
        let Some(arriving) = self.look(|db| mods::arriving(db, account, version))? else {
            return Ok(());
        };
        let checked = mods::look_inside(&self.store, &arriving).and_then(|found| {
            self.change(|db| mods::accept(db, account, version, &arriving, &found))
        });
        if let Err(Trouble::Other(_)) = checked {
            return checked;
        }
        if checked.is_err() {
            self.change(|db| mods::discard(db, account.id, Some(version)))?;
        }
        // It has already been decided: what fails here is tried again each day.
        let cleaned = self
            .store
            .delete(&mods::incoming(arriving.file))
            .and_then(|()| self.sweep());
        if let Err(trouble) = cleaned {
            eprintln!("{trouble}");
        }
        checked
    }

    pub fn file(&self, viewer: Viewer<'_>, version: i64) -> Outcome<Given> {
        let key = self.look(|db| mods::file(db, viewer, version))?;
        Ok(self.store.give(&key)?.ok_or(Refusal::NotFound)?)
    }

    /// Also from the console, for whoever cannot get in.
    pub fn erase(&self, handle: &str) -> Outcome<()> {
        self.change(|db| leaving::erase(db, handle))?;
        // The account is already gone: what fails here is tried again each day.
        if let Err(trouble) = self.sweep() {
            eprintln!("{trouble}");
        }
        Ok(())
    }

    /// Deletes what has been kept for long enough.
    pub fn purge(&self) -> Outcome<()> {
        self.change(|db| {
            leaving::purge(db)?;
            guard::forget(db)?;
            copies::forget_before(db, &self.pool.schema)
        })?;
        self.sweep()
    }

    /// The work of each day. It can be done twice.
    pub fn keep(&self) -> Outcome<String> {
        // What cannot be deleted today does not leave the day without a copy.
        let purged = self.purge();
        let kept = copies::keep(self)?;
        purged.map(|()| kept)
    }

    /// Deletes from the store what nobody uses.
    fn sweep(&self) -> Outcome<()> {
        let query = "SELECT key FROM leftover WHERE due <= $1";
        let keys = self.look(|db| db.all(query, &values![now()], |row| row.get::<String>(0)))?;
        let mut failed: Option<(String, Trouble)> = None;
        for key in keys {
            // One place can be out of reach while the others are not.
            let folder = folder_of(&key);
            if failed.as_ref().is_some_and(|(known, _)| known == folder) {
                continue;
            }
            if let Err(trouble) = self.store.delete(&key) {
                failed = Some((folder.to_owned(), trouble));
                continue;
            }
            self.change(|db| db.execute("DELETE FROM leftover WHERE key = $1", &values![key]))?;
        }
        failed.map_or(Ok(()), |(_, trouble)| Err(trouble))
    }

    pub fn save(&self, account: &Account, change: &CloudChange) -> Outcome<CloudLine> {
        self.spend(Act::Cloud, &account.handle)?;
        self.change(|db| cloud::save(db, account, change))
    }

    pub fn saved(&self, account: &Account, id: &str) -> Outcome<CloudItem> {
        self.look(|db| cloud::read(db, account, id))
    }

    pub fn pack(&self, code: &str) -> Outcome<String> {
        let code = read_code(code).ok_or(Refusal::NotFound)?;
        self.look(|db| publications::pack(db, &code))
    }

    pub fn image(&self, viewer: Viewer<'_>, id: i64) -> Outcome<Given> {
        let key = self.look(|db| publications::image(db, viewer, id))?;
        Ok(self.store.give(&key)?.ok_or(Refusal::NotFound)?)
    }

    pub fn call(&self, viewer: Viewer<'_>, call: Call) -> Outcome<Reply> {
        // What anyone can look at.
        let call = match call {
            Call::Browse(wanted) => {
                return self
                    .look(|db| publications::browse(db, viewer, wanted))
                    .map(Reply::Page);
            }
            Call::Publication { code } => {
                return self
                    .look(|db| publications::publication(db, viewer, &code))
                    .map(|found| Reply::Publication(Box::new(found)));
            }
            Call::People { words } => {
                return self
                    .look(|db| people::search(db, &words))
                    .map(Reply::People);
            }
            Call::Person { handle } => {
                return self
                    .look(|db| people::person(db, viewer, &handle))
                    .map(|found| Reply::Person(Box::new(found)));
            }
            Call::Challenges => {
                return self
                    .look(|db| publications::challenges(db, viewer))
                    .map(Reply::Challenges);
            }
            Call::Recalls => return self.look(mods::recalls).map(Reply::Recalls),
            Call::Release { code, number } => {
                return self
                    .look(|db| mods::release(db, &code, number))
                    .map(|found| Reply::Release(Box::new(found)));
            }
            Call::Releases => return self.look(mods::releases).map(Reply::Releases),
            other => other,
        };
        let me = viewer.ok_or(Refusal::SignInNeeded)?;
        let act = match &call {
            Call::Comment { .. } => Some(Act::Comment),
            Call::Report { .. } => Some(Act::Report),
            Call::Meet { .. }
            | Call::EditProfile { .. }
            | Call::Favourite { .. }
            | Call::Use { .. }
            | Call::Rate { .. }
            | Call::Follow { .. }
            | Call::Befriend { .. }
            | Call::Block { .. } => Some(Act::Social),
            Call::CloudRemove { .. } => Some(Act::Cloud),
            Call::Export => Some(Act::Export),
            _ => None,
        };
        if let Some(act) = act {
            self.spend(act, &me.handle)?;
        }
        let reads = matches!(
            call,
            Call::Me | Call::Cloud | Call::Export | Call::Queue | Call::Reports | Call::Record
        );
        let work = |db: &Db| match call {
            Call::Me => people::me(db, me).map(Reply::Me),
            Call::Meet { steam } => people::meet(db, me, &steam).map(Reply::Friends),
            Call::Notifications => people::notifications(db, me).map(Reply::Notifications),
            Call::EditProfile {
                name,
                bio,
                is_public,
            } => people::edit(db, me, &name, &bio, is_public),
            Call::Follow { handle, on } => people::follow(db, me, &handle, on),
            Call::Befriend { handle, on } => people::befriend(db, me, &handle, on),
            Call::Block { handle, on } => people::block(db, me, &handle, on),
            Call::Favourite { code, on } => {
                publications::mark(db, me, &code, publications::Mark::Favourite, on)
            }
            Call::Use { code, on } => {
                publications::mark(db, me, &code, publications::Mark::Usage, on)
            }
            Call::Rate { code, stars } => publications::rate(db, me, &code, stars),
            Call::Comment { code, body } => publications::comment(db, me, &code, &body),
            Call::RemoveComment { id, reason } => moderation::remove_comment(db, me, id, &reason),
            Call::Withdraw {
                code,
                version,
                reason,
                urgent,
            } => moderation::withdraw(db, me, &code, version, &reason, urgent),
            Call::Report {
                subject,
                reason,
                body,
            } => moderation::report(db, me, &subject, reason, &body),
            Call::Cloud => cloud::list(db, me).map(Reply::Cloud),
            Call::CloudRemove { id } => cloud::remove(db, me, &id),
            Call::Export => leaving::export(db, me).map(Reply::Export),
            call => {
                require(me.reviews(), Refusal::NotAllowed)?;
                moderation::review(db, me, call)
            }
        };
        if reads {
            self.look(work)
        } else {
            self.change(work)
        }
    }

    /// From the console of the server, which is how the first administrator is chosen.
    pub fn set_role(&self, handle: &str, role: Role) -> Outcome<()> {
        self.change(|db| {
            let changed = db.execute(
                "UPDATE account SET role = $2 WHERE handle = $1",
                &values![handle, Word(role)],
            )?;
            require(changed == 1, Refusal::NotFound)?;
            write_record(db, "(server)", "setRole", handle, Word(role))
        })
    }

    /// For someone with a role who has lost their authenticator.
    pub fn end_second(&self, handle: &str) -> Outcome<()> {
        self.change(|db| {
            let query = "SELECT id FROM account WHERE handle = $1";
            let account = db.first(query, &values![handle], |row| row.get(0))?;
            second::end(db, account.ok_or(Refusal::NotFound)?)?;
            write_record(db, "(server)", "removeSecond", handle, "")
        })
    }

    #[cfg(test)]
    pub fn sql(&self, statement: &str) {
        self.change(|db| db.batch(statement)).unwrap();
    }
}

/// Up to `last`, which for going back to a copy is not always the newest.
pub fn migrate(db: &Db, last: usize) -> Outcome<()> {
    db.batch("CREATE TABLE IF NOT EXISTS progress (migrations BIGINT NOT NULL)")?;
    let done: Option<i64> = db.first("SELECT migrations FROM progress", &[], |row| row.get(0))?;
    let done = done.unwrap_or(0) as usize;
    if done == last {
        return Ok(());
    }
    let pending = MIGRATIONS
        .get(done..last)
        .ok_or_else(|| other("the data is from a newer server"))?;
    for step in pending {
        db.batch(step)?;
    }
    db.batch("DELETE FROM progress")?;
    db.execute("INSERT INTO progress VALUES ($1)", &values![last])?;
    Ok(())
}

/// It is the one there was, with something more to say.
fn same_session(token: Option<&str>, authenticator: Option<String>) -> Option<Session> {
    Some(Session {
        token: token?.to_owned(),
        recovery_key: None,
        authenticator,
    })
}

/// For whoever has a role, others should be able to know.
fn note_second(db: &Db, viewer: &Account, action: &str) -> Outcome<()> {
    if viewer.locked || viewer.reviews() {
        write_record(db, &viewer.handle, action, &viewer.handle, "")?;
    }
    Ok(())
}

fn start_session(db: &Db, account: i64, strong: bool, key: Option<String>) -> Outcome<Session> {
    let token = random_words(40)?;
    db.execute(
        "DELETE FROM session WHERE expires_at <= $1",
        &values![now()],
    )?;
    db.execute(
        "INSERT INTO session VALUES ($1, $2, $3, $4)",
        &values![digest(&token), account, now() + SESSION_DAYS * DAY, strong],
    )?;
    Ok(Session {
        token,
        recovery_key: key,
        authenticator: None,
    })
}

pub fn end_sessions(db: &Db, account: i64) -> Outcome<()> {
    db.execute("DELETE FROM session WHERE account = $1", &values![account])?;
    Ok(())
}

pub fn write_record(
    db: &Db,
    actor: &str,
    action: &str,
    subject: &str,
    note: impl Into<Value>,
) -> Outcome<()> {
    let note: Value = note.into();
    db.execute(
        "INSERT INTO record (actor, action, subject, note, at) VALUES ($1, $2, $3, $4, $5)",
        &values![actor, action, subject, note, now()],
    )?;
    Ok(())
}

pub struct Notice<'a> {
    pub news: News,
    pub actor: Option<i64>,
    pub publication: Option<i64>,
    pub text: &'a str,
}

/// The same thing about the same again takes the place of the one before.
pub fn notify(db: &Db, account: i64, notice: &Notice<'_>) -> Outcome<()> {
    let Notice {
        news,
        actor,
        publication,
        text,
    } = *notice;
    db.execute("DELETE FROM notification WHERE account = $1 AND (at < $2 OR
         (news = $3 AND actor IS NOT DISTINCT FROM $4 AND publication IS NOT DISTINCT FROM $5 AND text = $6))", &values![
            account,
            now() - NEWS_DAYS * DAY,
            Word(news),
            actor,
            publication,
            text
        ])?;
    db.execute(
        "INSERT INTO notification (account, news, actor, publication, text, at)
         VALUES ($1, $2, $3, $4, $5, $6)",
        &values![account, Word(news), actor, publication, text, now()],
    )?;
    Ok(())
}

pub fn count_waiting(db: &Db, author: i64) -> Outcome<()> {
    let waiting: u32 = db.one(
        "SELECT count(*) FROM version v JOIN publication p ON p.id = v.publication
         WHERE p.author = $1 AND v.state = $2",
        &values![author, Word(State::Pending)],
        |row| row.get(0),
    )?;
    require(waiting < MAX_WAITING, Refusal::TooManyWaiting)
}

pub fn now() -> i64 {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH);
    elapsed.map_or(0, |elapsed| elapsed.as_secs() as i64)
}

pub fn other(error: impl ToString) -> Trouble {
    Trouble::Other(error.to_string())
}

pub fn digest(text: &str) -> Vec<u8> {
    Sha256::digest(text.as_bytes()).to_vec()
}

pub fn random<const N: usize>() -> Outcome<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(other)?;
    Ok(bytes)
}

pub fn random_id() -> Outcome<i64> {
    Ok((u64::from_le_bytes(random()?) & MAX_ID) as i64)
}

/// There are 32 letters, so none is likelier than the others.
fn random_words(letters: usize) -> Outcome<String> {
    let bytes: [u8; 40] = random()?;
    let letter = |byte: &u8| char::from(CODE_LETTERS[usize::from(byte % 32)]);
    Ok(bytes.iter().take(letters).map(letter).collect())
}

pub fn random_code() -> Outcome<String> {
    read_code(&random_words(8)?).ok_or_else(|| other("the code is not valid"))
}

fn hash(password: &str) -> Outcome<String> {
    require(
        PASSWORD.contains(&password.chars().count()),
        Refusal::WeakPassword,
    )?;
    let salt = SaltString::encode_b64(&random::<16>()?).map_err(other)?;
    // What OWASP recommends: 19 MiB, twice.
    let argon = Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        Params::new(19 * 1024, 2, 1, None).map_err(other)?,
    );
    let hash = argon.hash_password(password.as_bytes(), &salt);
    Ok(hash.map_err(other)?.to_string())
}
