#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about;
mod appearance;
mod art;
mod cloud;
mod commands;
mod community;
mod downloads;
mod explore;
mod forge;
mod friends;
mod loader;
mod mods;
mod notices;
mod packs;
mod play;
mod review;
mod saves;
mod sharing;
mod straight;
mod view;

use std::env;
use std::path::PathBuf;
use std::sync::Arc;

use explore::Network;
use forge::OpenProject;
use saves::SavePlaces;
use sharing::ChosenMod;
use tauri::{Manager, WebviewWindowBuilder};

/// Lets contributors keep development data away from their real profile.
const DATA_DIR_OVERRIDE: &str = "GUMMIHUB_DATA_DIR";
/// The same for the saved games, which are in the documents of the user.
const DOCUMENTS_OVERRIDE: &str = "GUMMIHUB_DOCUMENTS_DIR";

struct SettingsFile(PathBuf);

fn main() -> tauri::Result<()> {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = match env::var_os(DATA_DIR_OVERRIDE) {
                Some(path) => PathBuf::from(path),
                None => app.path().app_local_data_dir()?,
            };
            app.manage(OpenProject::default());
            app.manage(ChosenMod::default());
            app.manage(Arc::new(Network::new(data_dir.join("downloads.db"))));
            app.manage(SettingsFile(data_dir.join("settings.db")));
            let documents = match env::var_os(DOCUMENTS_OVERRIDE) {
                Some(path) => Some(PathBuf::from(path)),
                None => app.path().document_dir().ok(),
            };
            app.manage(SavePlaces {
                documents,
                data: data_dir.clone(),
            });
            // Created here, not by the configuration, so the web view follows the data folder.
            for window in &app.config().app.windows {
                WebviewWindowBuilder::from_config(app, window)?
                    .data_directory(data_dir.join("webview"))
                    .build()?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_overview,
            commands::choose_game_folder,
            commands::use_automatic_detection,
            commands::set_language,
            commands::select_game,
            commands::replace_settings_file,
            appearance::save_preferences,
            art::load_artwork,
            appearance::choose_picture,
            appearance::load_backdrop,
            appearance::save_backdrop,
            appearance::set_cover,
            appearance::open_folder,
            play::game_session,
            play::play,
            play::recover_installation,
            mods::load_library,
            mods::import_mods,
            mods::adopt_external_mods,
            mods::update_mod,
            mods::allow_mod,
            mods::rename_mod,
            mods::uninstall_mod,
            mods::remove_mod,
            mods::remove_version,
            mods::set_mod_enabled,
            mods::use_mod_version,
            mods::set_mod_priority,
            mods::activate_profile,
            mods::create_profile,
            mods::rename_profile,
            mods::remove_profile,
            mods::move_library,
            packs::export_profile,
            packs::open_pack,
            packs::import_pack,
            packs::locate_mods,
            packs::forget_missing_mods,
            packs::check_profile,
            packs::compare_profiles,
            packs::restore_profile,
            packs::remove_restore_point,
            saves::load_saves,
            saves::copy_saves,
            saves::preview_save_copy,
            saves::restore_save_copy,
            saves::remove_save_copy,
            forge::load_project,
            forge::open_project,
            forge::create_project,
            forge::describe_project,
            forge::project_conflicts,
            forge::rehearse_project,
            forge::build_project,
            forge::add_project,
            forge::show_project,
            explore::load_explore,
            explore::follow_link,
            explore::refresh_sources,
            explore::remove_source,
            explore::search_github,
            explore::open_page,
            explore::import_from_page,
            downloads::load_downloads,
            downloads::download_file,
            downloads::download_missing,
            downloads::install_mod,
            loader::bring_loader,
            downloads::complete_profile,
            downloads::pause_download,
            downloads::resume_download,
            downloads::remove_download,
            downloads::add_download,
            community::load_community,
            community::use_network,
            community::community_access,
            community::community_call,
            community::community_image,
            community::publish,
            community::open_shared,
            sharing::open_sheet_page,
            sharing::choose_mod_file,
            sharing::publish_mod,
            notices::load_notices,
            about::open_about,
            review::fetch_for_review,
            review::show_review,
            review::import_review,
            review::discard_review,
            cloud::sync_cloud,
            cloud::export_account,
        ])
        .run(tauri::generate_context!())
}
