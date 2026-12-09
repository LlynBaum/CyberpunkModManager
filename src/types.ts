// These mirror the Rust structs in src-tauri/src/mods_library.rs

export interface AppConfig {
  game_path: string;
  base_path: string;
}

export interface Folder {
  name: string;
  path: string;
}

export type ModFileType =
  | { type: "zip" }
  | { type: "rar" }
  | { type: "unknown"; value?: string };

export interface Mod {
  name: string;
  path: string;
  file_type: ModFileType;
}

// Because of #[serde(tag = "type", rename_all = "lowercase")] on LibraryItem,
// Serde flattens `type: "folder" | "mod"` right onto Folder / Mod!
export type LibraryItem =
  | ({ type: "folder" } & Folder)
  | ({ type: "mod" } & Mod);
