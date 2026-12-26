//! The community: who can do what, and what is kept of it.

use std::time::{SystemTime, UNIX_EPOCH};

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Argon2, Params};
use gummi_community::{
    Access, CODE_LETTERS, Call, CloudChange, CloudItem, CloudLine, Kind, News, PackMod, Refusal,
    Reply, Role, Session, State, Submission, is_handle, read_code,
};
use gummi_packages::Pack;
use sha2::{Digest, Sha256};

use crate::check;
use crate::db::{Db, Pool, Value, Word, values};
use crate::guard::{Act, Guard};
use crate::publications::Picture;
use crate::store::{Given, Store};
use crate::{cloud, copies, guard, leaving, moderation, people, publications};

/// Applied in order; `progress` says how many have run. Only append to this list.
pub const MIGRATIONS: [&str; 1] = [include_str!("schema.sql")];
pub const GAME: &str = "kh3";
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
    pub role: Role,
}

impl Account {
    pub fn reviews(&self) -> bool {
        self.role >= Role::Reviewer
    }
}

/// `None` is someone who has not signed in.
pub type Viewer<'a> = Option<&'a Account>;

pub struct Community {
    pub pool: Pool,
    pub store: Store,
    pub guard: Guard,
    /// How many bytes of pictures are kept at most.
    room: i64,
}

impl Community {
    pub fn open(pool: Pool, store: Store, guard: Guard, room: i64) -> Outcome<Self> {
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
                "SELECT a.id, a.handle, a.role, s.expires_at FROM session s
                 JOIN account a ON a.id = s.account
                 WHERE s.token = $1 AND s.expires_at > $2 AND a.suspended IS NULL",
                &values![digest(token), now()],
                |row| {
                    let account = Account {
                        id: row.get(0)?,
                        handle: row.get(1)?,
                        role: row.get::<Word<Role>>(2)?.0,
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
                    start_session(db, account, Some(key)).map(Some)
                })
            }
            Access::SignIn { handle, password } => {
                self.spend(Act::SignIn, &format!("@{handle}"))?;
                let account = self.with_password(&handle, &password)?;
                self.change(|db| start_session(db, account, None).map(Some))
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
                    let found = db.first(
                        "UPDATE account SET password = $3, recovery = $4
                             WHERE handle = $1 AND recovery = $2 AND suspended IS NULL
                             RETURNING id",
                        &values![handle, digest(&key), password, digest(&next)],
                        |row| row.get(0),
                    )?;
                    let Some(account) = found else {
                        return refuse(Refusal::WrongKey);
                    };
                    end_sessions(db, account)?;
                    start_session(db, account, Some(next)).map(Some)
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
                    start_session(db, viewer.id, None).map(Some)
                })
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

    pub fn publish(&self, account: &Account, submission: Submission) -> Outcome<String> {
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
        if !pictures.is_empty() {
            self.change(|db| publications::make_room(db, &pictures, self.room))?;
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
        sent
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
        self.purge()?;
        copies::keep(self)
    }

    /// Deletes from the store what nobody uses.
    fn sweep(&self) -> Outcome<()> {
        let query = "SELECT key FROM leftover WHERE due <= $1";
        let keys = self.look(|db| db.all(query, &values![now()], |row| row.get::<String>(0)))?;
        for key in keys {
            self.store.delete(&key)?;
            self.change(|db| db.execute("DELETE FROM leftover WHERE key = $1", &values![key]))?;
        }
        Ok(())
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
            other => other,
        };
        let me = viewer.ok_or(Refusal::SignInNeeded)?;
        let act = match &call {
            Call::Comment { .. } => Some(Act::Comment),
            Call::Report { .. } => Some(Act::Report),
            Call::EditProfile { .. }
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
            } => moderation::withdraw(db, me, &code, version, &reason),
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

fn start_session(db: &Db, account: i64, key: Option<String>) -> Outcome<Session> {
    let token = random_words(40)?;
    db.execute(
        "DELETE FROM session WHERE expires_at <= $1",
        &values![now()],
    )?;
    db.execute(
        "INSERT INTO session VALUES ($1, $2, $3)",
        &values![digest(&token), account, now() + SESSION_DAYS * DAY],
    )?;
    Ok(Session {
        token,
        recovery_key: key,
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

/// Read again when it is shown: what is kept is the pack.
pub fn pack_mods(kind: Kind, text: Option<&str>) -> Outcome<Vec<PackMod>> {
    let (Kind::Pack, Some(text)) = (kind, text) else {
        return Ok(Vec::new());
    };
    let pack = Pack::parse(text, GAME).map_err(other)?;
    let mods = pack.mods.iter().map(|reference| {
        let origin = pack.origins.get(&reference.content.sha256);
        PackMod {
            name: reference.name.clone(),
            file: reference.file_name.clone(),
            size: reference.content.size,
            page: origin.map(|origin| origin.page().to_string()),
            downloadable: origin.is_some_and(|origin| origin.release().is_some()),
        }
    });
    Ok(mods.collect())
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

fn random<const N: usize>() -> Outcome<[u8; N]> {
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
