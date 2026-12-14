// These mirror the Rust structs in src-tauri/src/mods_library.rs & ka/mod.rs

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
  | { type: "7z" }
  | { type: "sevenz" }
  | { type: "unknown"; value?: string };

export function formatModFileType(ft: ModFileType): string {
  return ft.type === "sevenz" ? "7Z" : ft.type.toUpperCase();
}

export interface Mod {
  name: string;
  path: string;
  file_type: ModFileType;
}

export interface Collection {
  name: string;
  mods: Mod[];
}

// Because of #[serde(tag = "type", rename_all = "lowercase")] on LibraryItem,
// Serde flattens `type: "folder" | "mod"` right onto Folder / Mod!
export type LibraryItem =
  | ({ type: "folder" } & Folder)
  | ({ type: "mod" } & Mod);
