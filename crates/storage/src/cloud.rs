//! What the user keeps in the cloud of each account, and how it was the last time that this
//! computer and the server had the same.

use std::collections::BTreeMap;

use gummi_core::Game;
use rusqlite::params;

use crate::{SettingsStore, StorageError};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CloudLink {
    /// `None` until it has been the same once.
    pub revision: Option<i64>,
    pub changed_at: i64,
    /// Identifies the content that it had then.
    pub content: Vec<u8>,
}

impl SettingsStore {
    /// By their identifier: those of a game and those of none.
    pub fn cloud_links(
        &self,
        account: &str,
        game: Game,
    ) -> Result<BTreeMap<String, CloudLink>, StorageError> {
        let mut query = self.connection.prepare(
            "SELECT id, revision, changed_at, content FROM cloud_link
             WHERE account = ?1 AND (game IS NULL OR game = ?2)",
        )?;
        let links = query.query_map([account, game.id()], |row| {
            let link = CloudLink {
                revision: row.get(1)?,
                changed_at: row.get(2)?,
                content: row.get(3)?,
            };
            Ok((row.get(0)?, link))
        })?;
        Ok(links.collect::<rusqlite::Result<_>>()?)
    }

    pub fn set_cloud_link(
        &self,
        account: &str,
        id: &str,
        game: Option<Game>,
        link: &CloudLink,
    ) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT OR REPLACE INTO cloud_link VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                account,
                id,
                link.revision,
                link.changed_at,
                link.content,
                game.map(Game::id)
            ],
        )?;
        Ok(())
    }

    pub fn forget_cloud_link(&self, account: &str, id: &str) -> Result<(), StorageError> {
        self.connection.execute(
            "DELETE FROM cloud_link WHERE account = ?1 AND id = ?2",
            [account, id],
        )?;
        Ok(())
    }

    pub fn forget_cloud(&self, account: &str) -> Result<(), StorageError> {
        self.connection
            .execute("DELETE FROM cloud_link WHERE account = ?1", [account])?;
        Ok(())
    }
}
