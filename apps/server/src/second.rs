//! The second factor: codes of an authenticator, as RFC 6238 says and all of them do.

use gummi_community::Refusal;
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;

use crate::community::{Outcome, now, refuse, require};
use crate::db::{Db, values};

const LETTERS: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const STEP: i64 = 30;

/// 160 bits, written as they are typed in an authenticator.
pub fn secret(random: &[u8; 32]) -> String {
    let letter = |byte: &u8| char::from(LETTERS[usize::from(byte % 32)]);
    random.iter().map(letter).collect()
}

pub fn address(secret: &str, handle: &str) -> String {
    format!("otpauth://totp/GummiHub:{handle}?secret={secret}&issuer=GummiHub")
}

fn key(secret: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    let (mut held, mut bits) = (0u32, 0);
    for letter in secret.bytes() {
        let value = LETTERS.iter().position(|known| *known == letter);
        held = (held << 5) | value.unwrap_or(0) as u32;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            bytes.push((held >> bits) as u8);
            held &= (1 << bits) - 1;
        }
    }
    bytes
}

fn code(secret: &str, step: i64) -> Option<String> {
    let mut mac = Hmac::<Sha1>::new_from_slice(&key(secret)).ok()?;
    mac.update(&step.to_be_bytes());
    let sum = mac.finalize().into_bytes();
    let start = usize::from(sum[19] & 15);
    let part = u32::from_be_bytes(sum[start..start + 4].try_into().ok()?) & 0x7fff_ffff;
    Some(format!("{:06}", part % 1_000_000))
}

/// The time of a code that is right now, or was or will be in half a minute.
fn step_of(secret: &str, typed: &str, now: i64) -> Option<i64> {
    let typed: String = typed.chars().filter(|c| !c.is_whitespace()).collect();
    let step = now / STEP;
    (step - 1..=step + 1).find(|step| code(secret, *step).is_some_and(|code| code == typed))
}

/// Each code is for once: whoever sees it typed cannot use it.
pub fn check(db: &Db, account: i64, typed: &str) -> Outcome<()> {
    let found: Option<(Option<String>, i64)> = db.first(
        "SELECT second, second_step FROM account WHERE id = $1",
        &values![account],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let Some((Some(secret), last)) = found else {
        return refuse(Refusal::WrongCode);
    };
    let step = step_of(&secret, typed, now()).filter(|step| *step > last);
    let step = step.ok_or(Refusal::WrongCode)?;
    db.execute(
        "UPDATE account SET second_step = $2 WHERE id = $1",
        &values![account, step],
    )?;
    Ok(())
}

pub fn is_on(db: &Db, account: i64) -> Outcome<bool> {
    let query = "SELECT 1 FROM account WHERE id = $1 AND second IS NOT NULL";
    db.exists(query, &values![account])
}

pub fn begin(db: &Db, account: i64, secret: &str) -> Outcome<()> {
    require(!is_on(db, account)?, Refusal::BadRequest)?;
    db.execute(
        "UPDATE account SET second_new = $2 WHERE id = $1",
        &values![account, secret],
    )?;
    Ok(())
}

/// Whoever has begun shows that their authenticator works.
pub fn confirm(db: &Db, account: i64, typed: &str) -> Outcome<()> {
    let changed = db.execute(
        "UPDATE account SET second = second_new, second_new = NULL, second_step = 0
         WHERE id = $1 AND second IS NULL AND second_new IS NOT NULL",
        &values![account],
    )?;
    require(changed == 1, Refusal::BadRequest)?;
    check(db, account, typed)
}

pub fn end(db: &Db, account: i64) -> Outcome<()> {
    db.execute(
        "UPDATE account SET second = NULL, second_new = NULL WHERE id = $1",
        &values![account],
    )?;
    db.execute(
        "UPDATE session SET strong = false WHERE account = $1",
        &values![account],
    )?;
    Ok(())
}

#[cfg(test)]
pub fn now_code(secret: &str, later: i64) -> String {
    code(secret, now() / STEP + later).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The examples of RFC 6238, with six figures.
    #[test]
    fn the_codes_are_the_ones_of_the_standard() {
        let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        for (time, right) in [
            (59, "287082"),
            (1_111_111_109, "081804"),
            (2_000_000_000, "279037"),
        ] {
            assert_eq!(step_of(secret, right, time), Some(time / STEP));
            assert_eq!(step_of(secret, right, time + 90), None);
        }
        assert_eq!(super::secret(&[7; 32]).len(), 32);
    }
}
