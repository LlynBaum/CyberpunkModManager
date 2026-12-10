import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { AppConfig, Folder, LibraryItem } from "./types";
import "./App.css";

const DEFAULT_CONFIG: AppConfig = {
  game_path: "/home/darki/.local/share/Steam/steamapps/common/Cyberpunk 2077/",
  base_path: "/home/darki/Documents/Cyberpunk Mods/",
};

function App() {
  const [folderStack, setFolderStack] = useState<Folder[]>([]);
  const [items, setItems] = useState<LibraryItem[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState<string | null>(null);

  const currentFolder = folderStack[folderStack.length - 1];

  async function handleInstallMod(item: Extract<LibraryItem, { type: "mod" }>) {
    try {
      setError(null);
      setStatus(`Installing ${item.name}...`);
      await invoke("install_mod", {
        appConfig: DEFAULT_CONFIG,
        modFile: {
          name: item.name,
          path: item.path,
          file_type: item.file_type,
        },
      });
      setStatus(`Installed ${item.name}`);
    } catch (err) {
      setStatus(null);
      setError(String(err));
    }
  }

  async function openFolder(folder: Folder, pushToStack = true) {
    try {
      setError(null);
      const content = await invoke<LibraryItem[]>("get_items", { folder });
      setItems(content);
      if (pushToStack) {
        setFolderStack((prev) => [...prev, folder]);
      }
    } catch (err) {
      setError(String(err));
    }
  }

  async function goBack() {
    if (folderStack.length <= 1) return;
    const nextStack = folderStack.slice(0, -1);
    const parentFolder = nextStack[nextStack.length - 1];
    setFolderStack(nextStack);
    await openFolder(parentFolder, false);
  }

  useEffect(() => {
    async function init() {
      try {
        const root = await invoke<Folder>("get_root_folder", {
          appConfig: DEFAULT_CONFIG,
        });
        await openFolder(root, true);
      } catch (err) {
        setError(String(err));
      }
    }

    init();
  }, []);

  return (
    <main className="app">
      <header className="topbar">
        <div className="title-block">
          <span className="eyebrow">CYBERPUNK 2077 // MOD MANAGER</span>
          <h1>Mod Library</h1>
        </div>
        { currentFolder && (
          <button
            className="btn"
            onClick={() => openFolder(currentFolder, false)}
          >
            Refresh
          </button>
        )}
      </header>

      <div className="pathbar">
        <button
          className="btn"
          disabled={folderStack.length <= 1}
          onClick={goBack}
        >
          ← Back
        </button>
        <span className="current-path">
          {currentFolder ? currentFolder.path : "Loading..."}
        </span>
      </div>

      {error && <div className="error-banner">Rust Error: {error}</div>}
      {status && <div className="status-banner">{status}</div>}

      <ul className="item-list">
        {items.length === 0 && !error && (
          <li className="empty-state">No folders or mods found here.</li>
        )}

        {items.map((item) =>
          item.type === "folder" ? (
            <li
              key={item.path}
              className="item-row folder-row"
              onClick={() => openFolder({ name: item.name, path: item.path })}
            >
              <span className="badge folder-badge">DIR</span>
              <span className="item-name">{item.name}</span>
              <span className="item-action">Open →</span>
            </li>
          ) : (
            <li key={item.path} className="item-row mod-row">
              <span className="badge mod-badge">
                {item.file_type.type.toUpperCase()}
              </span>
              <span className="item-name">{item.name}</span>
              <button
                className="btn btn-accent"
                onClick={() => handleInstallMod(item)}
              >
                Install
              </button>
            </li>
          )
        )}
      </ul>
    </main>
  );
}

export default App;
