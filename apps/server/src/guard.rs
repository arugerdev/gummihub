//! Limits of abuse. How much each address asks is counted in memory, and for each copy of the
//! server. The rest is in the database, because there can be several.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use gummi_community::Refusal;
use sha2::{Digest, Sha256};

use crate::community::{Outcome, now, refuse};
use crate::db::{Db, values};

const HOUR: Duration = Duration::from_secs(3600);
const DAY: Duration = Duration::from_secs(24 * 3600);
const MANY_KEYS: usize = 50_000;

#[derive(Debug, Clone, Copy)]
pub enum Act {
    Register,
    /// By address and also by account, because an attacker can have many addresses.
    SignIn,
    Publish,
    /// Having a file read and checked, which takes the server a while.
    Check,
    /// Guessing a second factor, for whoever already knows the password.
    Code,
    Comment,
    Report,
    /// Following, liking and the like.
    Social,
    /// Changing a profile of the cloud.
    Cloud,
    Export,
}

impl Act {
    fn limit(self) -> (u32, Duration) {
        match self {
            Self::Register => (10, HOUR),
            Self::SignIn => (20, Duration::from_secs(600)),
            Self::Publish => (20, DAY),
            Self::Check => (60, DAY),
            Self::Code => (10, HOUR),
            Self::Comment => (30, HOUR),
            Self::Report => (20, DAY),
            Self::Social => (200, HOUR),
            Self::Cloud => (400, HOUR),
            Self::Export => (10, HOUR),
        }
    }
}

struct Window {
    since: Instant,
    spent: u32,
}

pub struct Guard {
    asking: Mutex<HashMap<String, Window>>,
    /// So that whoever has the data cannot know who was counted.
    key: String,
}

impl Guard {
    /// `secret` is something that is not in the data.
    pub fn new(secret: &str) -> Self {
        Self {
            asking: Mutex::default(),
            key: secret.to_owned(),
        }
    }

    pub fn ask(&self, who: &str) -> Result<(), Refusal> {
        let (limit, period) = (600, Duration::from_secs(60));
        let now = Instant::now();
        let mut windows = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        if windows.len() >= MANY_KEYS {
            windows.retain(|_, window| now.duration_since(window.since) < period);
        }
        let start = || Window {
            since: now,
            spent: 0,
        };
        let window = windows.entry(who.to_owned()).or_insert_with(start);
        if now.duration_since(window.since) >= period {
            *window = start();
        }
        if window.spent >= limit {
            return Err(Refusal::TooFast);
        }
        window.spent += 1;
        Ok(())
    }

    /// It counts even if what comes next is refused.
    pub fn spend(&self, db: &Db, act: Act, who: &str) -> Outcome<()> {
        let (limit, period) = act.limit();
        let who = Sha256::digest(format!("{act:?}\n{who}\n{}", self.key)).to_vec();
        let spent: i64 = db.one(
            "INSERT INTO spent VALUES ($1, $2, 1) ON CONFLICT (who) DO UPDATE SET
                count = CASE WHEN spent.since <= $2 - $3 THEN 1 ELSE spent.count + 1 END,
                since = CASE WHEN spent.since <= $2 - $3 THEN $2 ELSE spent.since END
             RETURNING count",
            &values![who, now(), period.as_secs() as i64],
            |row| row.get(0),
        )?;
        if spent > i64::from(limit) {
            return refuse(Refusal::TooFast);
        }
        Ok(())
    }
}

/// No limit lasts longer.
pub fn forget(db: &Db) -> Outcome<()> {
    let before = now() - DAY.as_secs() as i64;
    db.execute("DELETE FROM spent WHERE since < $1", &values![before])?;
    Ok(())
}
