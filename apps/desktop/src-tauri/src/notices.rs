//! Warns about the mods of the library that the community withdrew for being harmful, and about a
//! new GummiHub. The whole list is asked for and compared here, so the server does not know what
//! anybody has.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use gummi_community::{Call, Recall, Reply};
use gummi_library::Library;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::SettingsFile;
use crate::community::{Visit, store};
use crate::mods::{Failure, Outcome, hex, in_background, open_library};

const ASK_AGAIN_SECONDS: u64 = 60 * 60;

/// The last list, for when there is no connection.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Known {
    server: String,
    asked_at: u64,
    list: Vec<Recall>,
    app: Option<String>,
}

#[derive(Serialize)]
pub struct RecalledMod {
    id: i64,
    name: String,
    /// How it was called in the community.
    title: String,
    reason: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notices {
    recalled: Vec<RecalledMod>,
    new_version: Option<String>,
}

#[tauri::command]
pub async fn load_notices(file: State<'_, SettingsFile>) -> Outcome<Notices> {
    let path = file.0.clone();
    in_background(move || {
        let known = known(&path)?;
        let recalled = match known.list.as_slice() {
            [] => Vec::new(),
            list => find(&open_library(&path)?, list)?,
        };
        let mine = env!("CARGO_PKG_VERSION");
        Ok(Notices {
            recalled,
            new_version: known.app.filter(|app| is_later(app, mine)),
        })
    })
    .await
}

fn is_later(other: &str, mine: &str) -> bool {
    let read = |version: &str| {
        let parts: Result<Vec<u32>, _> = version.split('.').map(str::parse).collect();
        parts.ok().filter(|parts| parts.len() == 3)
    };
    matches!((read(other), read(mine)), (Some(other), Some(mine)) if other > mine)
}

fn known(settings_file: &Path) -> Outcome<Known> {
    let failed = |error| Failure::new("settings", error);
    let store = store(settings_file)?;
    let known = store.recalls().map_err(failed)?;
    let known: Known = known
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    // Without a community nobody is asked, but what it said is still true.
    let Some(visit) = Visit::current(settings_file)? else {
        return Ok(known);
    };
    let server = visit.server.address();
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_or(0, |now| now.as_secs());
    let is_recent = now.saturating_sub(known.asked_at) < ASK_AGAIN_SECONDS;
    if known.server == server && is_recent && known.asked_at <= now {
        return Ok(known);
    }
    let Ok(Reply::Recalls(list)) = visit.server.call(&Call::Recalls, None) else {
        return Ok(known);
    };
    let app = visit.server.app_version().unwrap_or(known.app);
    let known = Known {
        server: server.to_owned(),
        asked_at: now,
        list,
        app,
    };
    let text = serde_json::to_string(&known).map_err(|error| Failure::new("other", error))?;
    store.set_recalls(&text).map_err(failed)?;
    Ok(known)
}

fn find(library: &Library, list: &[Recall]) -> Outcome<Vec<RecalledMod>> {
    let mods = library.catalog.mods()?.into_iter();
    let found = mods.filter_map(|item| {
        let recall = item.versions.iter().find_map(|version| {
            let sha256 = hex(&version.content.sha256);
            list.iter().find(|recall| recall.sha256 == sha256)
        })?;
        Some(RecalledMod {
            id: item.id.0,
            name: item.name,
            title: recall.title.clone(),
            reason: recall.reason.clone(),
        })
    });
    Ok(found.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_later_version_is_told() {
        assert!(is_later("0.2.0", "0.1.9") && is_later("0.10.0", "0.9.0"));
        for other in [
            "0.1.0",
            "0.0.9",
            "1",
            "",
            "0.2.0-beta",
            "https://example.com",
        ] {
            assert!(!is_later(other, "0.1.0"), "{other}");
        }
    }
}
