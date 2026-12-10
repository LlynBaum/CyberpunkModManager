mod mods_library;
mod staging;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![mods_library::get_root_folder, mods_library::get_items, mods_library::install_mod])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
