//! The community server of GummiHub. How to run it is in `docs/gumminet.md`.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::panic, clippy::expect_used))]

mod check;
mod cloud;
pub mod community;
pub mod copies;
mod db;
mod guard;
mod http;
mod leaving;
mod legal;
mod moderation;
mod mods;
mod people;
mod publications;
mod second;
mod store;
#[cfg(test)]
mod tests;
mod web;

use std::env;
use std::path::PathBuf;
use std::sync::Arc;

use community::{Community, Outcome, Room, other};
use db::Pool;
use guard::Guard;
pub use http::{Server, router};
use store::Store;

/// Where the tables are.
const SCHEMA: &str = "gumminet";
const GIB: f64 = (1u64 << 30) as f64;
/// Neon keeps 5 for free, and the copies also need room.
const ROOM: i64 = 4 << 30;

fn given(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

fn needed(name: &str) -> Outcome<String> {
    given(name).ok_or_else(|| other(format!("{name} is missing")))
}

/// The mods can be in another place, for example at home, where there is more room.
fn mods_store() -> Outcome<Option<Store>> {
    if let Some(folder) = given("GUMMINET_MODS_FILES") {
        return Ok(Some(Store::Folder(PathBuf::from(folder))));
    }
    let Some(endpoint) = given("GUMMINET_MODS_ENDPOINT") else {
        return Ok(None);
    };
    let store = Store::bucket(
        &endpoint,
        &needed("GUMMINET_MODS_REGION")?,
        &needed("GUMMINET_MODS_BUCKET")?,
        &needed("GUMMINET_MODS_KEY_ID")?,
        &needed("GUMMINET_MODS_SECRET")?,
    );
    store.map(Some)
}

fn room(name: &str) -> Outcome<Option<i64>> {
    let Some(gib) = given(name) else {
        return Ok(None);
    };
    let gib: f64 = gib
        .parse()
        .map_err(|_| other(format!("{name} is not a number")))?;
    Ok(Some((gib * GIB) as i64))
}

fn own_store() -> Outcome<Store> {
    if let Some(folder) = given("GUMMINET_FILES") {
        return Ok(Store::Folder(PathBuf::from(folder)));
    }
    // With the names that Neon and the tools of S3 use.
    Store::bucket(
        &needed("AWS_ENDPOINT_URL_S3")?,
        &needed("AWS_REGION")?,
        &needed("GUMMINET_BUCKET")?,
        &needed("AWS_ACCESS_KEY_ID")?,
        &needed("AWS_SECRET_ACCESS_KEY")?,
    )
}

/// What the environment variables say. It must not be called inside an asynchronous task.
pub fn community() -> Outcome<Community> {
    let database = needed("DATABASE_URL")?;
    let all = room("GUMMINET_ROOM_GIB")?.unwrap_or(ROOM);
    let own = own_store()?;
    let (store, mods) = match mods_store()? {
        Some(mods) => {
            let limit = room("GUMMINET_MODS_ROOM_GIB")?;
            let limit = limit.ok_or_else(|| other("GUMMINET_MODS_ROOM_GIB is missing"))?;
            let store = Store::Apart {
                own: Box::new(own),
                mods: Box::new(mods),
            };
            (store, Some(limit))
        }
        None => (own, None),
    };
    Community::open(
        Pool::new(&database, SCHEMA)?,
        store,
        Guard::new(&database),
        Room { all, mods },
    )
}

pub fn server() -> Outcome<Arc<Server>> {
    Ok(Arc::new(Server::new(
        community()?,
        given("GUMMINET_APP_VERSION"),
        given("GUMMINET_RESPONSIBLE"),
        given("GUMMINET_CLIENT_HEADER"),
        given("CRON_SECRET"),
    )))
}
