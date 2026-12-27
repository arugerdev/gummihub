//! What can be read about GummiHub outside of it.

use serde::Deserialize;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};

use crate::community::official;
use crate::mods::{Failure, Outcome, in_background};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Page {
    Download,
    Rules,
    Privacy,
    Source,
    /// Those of what GummiHub is made with. It is next to the program once it is installed.
    Licences,
}

#[tauri::command]
pub async fn open_about(app: AppHandle, page: Page, english: bool) -> Outcome<()> {
    in_background(move || {
        let not_opened = |error: &dyn std::fmt::Display| Failure::new("pageNotOpened", error);
        let language = if english { "en" } else { "es" };
        let within = |place: &str| -> Outcome<String> {
            Ok(format!("{}/{language}{place}", official()?.address()))
        };
        let address = match page {
            Page::Download => within("#download")?,
            Page::Rules => within("/rules")?,
            Page::Privacy => within("/privacy")?,
            Page::Source => env!("CARGO_PKG_REPOSITORY").to_owned(),
            Page::Licences => {
                let file = app.path().resolve("licences.txt", BaseDirectory::Resource);
                let file = file.map_err(|error| not_opened(&error))?;
                return tauri_plugin_opener::open_path(file, None::<&str>)
                    .map_err(|error| not_opened(&error));
            }
        };
        tauri_plugin_opener::open_url(address, None::<&str>).map_err(|error| not_opened(&error))
    })
    .await
}
