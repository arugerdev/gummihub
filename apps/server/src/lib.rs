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
mod moderation;
mod mods;
mod people;
mod publications;
mod second;
mod store;
#[cfg(test)]
mod tests;

use std::env;
use std::path::PathBuf;
use std::sync::Arc;

use community::{Community, Outcome, other};
use db::Pool;
use guard::Guard;
pub use http::{Server, router};
use store::Store;

/// Where the tables are.
const SCHEMA: &str = "gumminet";
const GIB: f64 = (1u64 << 30) as f64;
/// Neon keeps 5 for free, and the copies also need room.
const ROOM_GIB: &str = "4";

fn given(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

fn needed(name: &str) -> Outcome<String> {
    given(name).ok_or_else(|| other(format!("{name} is missing")))
}

fn store() -> Outcome<Store> {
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
    let room: f64 = given("GUMMINET_ROOM_GIB")
        .as_deref()
        .unwrap_or(ROOM_GIB)
        .parse()
        .map_err(|_| other("GUMMINET_ROOM_GIB is not a number"))?;
    Community::open(
        Pool::new(&database, SCHEMA)?,
        store()?,
        Guard::new(&database),
        (room * GIB) as i64,
    )
}

pub fn server() -> Outcome<Arc<Server>> {
    Ok(Arc::new(Server::new(
        community()?,
        given("GUMMINET_NAME").unwrap_or_else(|| "GummiNet".into()),
        given("GUMMINET_CLIENT_HEADER"),
        given("CRON_SECRET"),
    )))
}
