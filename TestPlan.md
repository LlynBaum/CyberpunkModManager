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

- uninstall_mod
  - deletes files from chosen mod (other files untouched)
  - uninstalled mod removed from deploy JSON
- clear_all_mods
  - removes all mod files (other non-mod files untouched)
  - deploy JSON is empty
- deploy_mod
  - creates expected hard links
  - mod is added to deploy JSON with all deployed files
  - removes installed mod, before installing again (just test that it won't fail when calling mutliple times for same mod)

# Collections

- 