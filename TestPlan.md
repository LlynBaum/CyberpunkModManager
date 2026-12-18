# Staging

- get_mod_paths
  - Root Files are ignored
  - returns list of all files found (relative file path)
  - writes ModName with all staged files to JSON 
  - returns Ok for `["archive", "r6", "bin", "red4ext", "mods", "engine"]` folders
  - returns Error when finding another invalid file
- remove_staged_mod
  - clears directory for the mod (only this mod, others untouched), so no files are left
  - removes the mod from staging list JSON
- clear_staged_mod
  - clears whole stating directory and empties staging list JSON

# Deploy

- get_deployed_mods
  - TODO
- uninstall_mod
  - deletes files from chosen mod (other files untouched)
  - uninstalled mod removed from deploy JSON
- clear_all_mods
  - removes all mod files (other non-mod files untouched)
  - deploy JSON is empty
- is_mod_deployed
  - TODO
- check_is_deployed
  - TODO
- deploy_mod
  - creates expected hard links
  - mod is added to deploy JSON with all deployed files
  - removes installed mod, before installing again (just test that it won't fail when calling mutliple times for same mod)


# Collections

- create_collection
- rename_collection
- delete_collection
- get_all_collection_names
- get_collection
- get_all_collection_of_mod
- add_mod_to_collection
- add_folder_to_collection
- remove_from_collection
- update_mod_name_in_collections
- remove_from_all_collections

# mods_library

*Integration Tests*

- load_items_from_folder
- import_mod_archive
- update_mod_archive
- move_mod
- rename_mod_archive_internal
- delete_mod_archive
- create_folder
- delete_folder
- rename_folder
- delete_all_mods_from_collections
- install_mod
- install_mod_internal
- uninstall_mod_internal
- clear_all_mods