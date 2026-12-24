mod mods_library;
mod staging;
mod deploy;
mod extractors;
mod collections;
mod app_config;
mod nexus;
mod window_state;

#[cfg(test)]
mod test_utils;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            window_state::restore_window_state(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            window_state::handle_window_event(window, event);
        })
        .invoke_handler(tauri::generate_handler![
            mods_library::get_root_folder,
            mods_library::get_items,
            mods_library::install_mod,
            mods_library::uninstall_mod,
            mods_library::clear_all_mods,
            mods_library::import_mod_archive,
            mods_library::scan_mods_in_folder_for_nexus_id,
            mods_library::scan_mod_for_nexus_id,
            mods_library::update_mod_archive,
            mods_library::move_mod,
            mods_library::rename_mod_archive,
            mods_library::delete_mod_archive,
            mods_library::create_folder,
            mods_library::rename_folder,
            mods_library::delete_folder,
            deploy::get_deployed_mods,
            collections::create_collection,
            collections::rename_collection,
            collections::delete_collection,
            collections::list_collections,
            collections::get_collection,
            collections::list_all_collection_of_mod,
            collections::add_to_collection,
            collections::add_folder_to_collection,
            collections::remove_from_collection,
            nexus::get_nexus_mod_ids,
            nexus::set_nexus_mod_id,
            app_config::load_app_config,
            app_config::save_app_config,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
