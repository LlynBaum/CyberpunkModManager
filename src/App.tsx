import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { SettingsModal } from "./components/SettingsModal";
import { AppConfig, Folder, LibraryItem } from "./types";
import "./App.css";

const DEFAULT_CONFIG: AppConfig = {
  game_path: "/home/darki/.local/share/Steam/steamapps/common/Cyberpunk 2077/",
  base_path: "/home/darki/Documents/Cyberpunk Mods/",
};

type BusyAction =
  | { kind: "install"; modPath: string; modName: string }
  | { kind: "uninstall"; modPath: string; modName: string }
  | { kind: "clear" };

function App() {
  const [appConfig, setAppConfig] = useState<AppConfig>(DEFAULT_CONFIG);
  const [showSettings, setShowSettings] = useState(false);
  const [folderStack, setFolderStack] = useState<Folder[]>([]);
  const [items, setItems] = useState<LibraryItem[]>([]);
  const [deployedMods, setDeployedMods] = useState<Set<string>>(new Set());
  const [isLoadingFolder, setIsLoadingFolder] = useState(false);
  const [busyAction, setBusyAction] = useState<BusyAction | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState<string | null>(null);

  const currentFolder = folderStack[folderStack.length - 1];
  const isBusy = isLoadingFolder || busyAction !== null;

  // Auto-dismiss finished status messages after 4 seconds (never while an operation is still running)
  useEffect(() => {
    if (!status || busyAction !== null) return;
    const timer = window.setTimeout(() => {
      setStatus(null);
    }, 4000);
    return () => window.clearTimeout(timer);
  }, [status, busyAction]);

  async function refreshDeployedMods(config: AppConfig = appConfig) {
    const names = await invoke<string[]>("get_deployed_mods", {
      appConfig: config,
    });
    setDeployedMods(new Set(names));
  }

  async function loadLibraryForConfig(config: AppConfig) {
    try {
      setIsLoadingFolder(true);
      setError(null);
      const [root] = await Promise.all([
        invoke<Folder>("get_root_folder", { appConfig: config }),
        refreshDeployedMods(config),
      ]);
      const content = await invoke<LibraryItem[]>("get_items", { folder: root });
      setItems(content);
      setFolderStack([root]);
    } catch (err) {
      setFolderStack([]);
      setItems([]);
      setError(String(err));
    } finally {
      setIsLoadingFolder(false);
    }
  }

  async function handleSaveSettings(nextConfig: AppConfig) {
    setAppConfig(nextConfig);
    setShowSettings(false);
    setStatus("Updated paths in memory");
    await loadLibraryForConfig(nextConfig);
  }

  async function handleInstallMod(item: Extract<LibraryItem, { type: "mod" }>) {
    try {
      setError(null);
      setBusyAction({ kind: "install", modPath: item.path, modName: item.name });
      setStatus(`Unpacking & installing ${item.name}...`);
      await invoke("install_mod", {
        appConfig,
        modFile: {
          name: item.name,
          path: item.path,
          file_type: item.file_type,
        },
      });
      await refreshDeployedMods();
      setStatus(`Installed ${item.name}`);
    } catch (err) {
      setStatus(null);
      setError(String(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleUninstallMod(item: Extract<LibraryItem, { type: "mod" }>) {
    try {
      setError(null);
      setBusyAction({
        kind: "uninstall",
        modPath: item.path,
        modName: item.name,
      });
      setStatus(`Uninstalling ${item.name}...`);
      await invoke("uninstall_mod", {
        appConfig,
        modFile: {
          name: item.name,
          path: item.path,
          file_type: item.file_type,
        },
      });
      await refreshDeployedMods();
      setStatus(`Uninstalled ${item.name}`);
    } catch (err) {
      setStatus(null);
      setError(String(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function handleClearAllMods() {
    try {
      setError(null);
      setBusyAction({ kind: "clear" });
      setStatus("Clearing all deployed mods...");
      await invoke("clear_all_mods", {
        appConfig,
      });
      await refreshDeployedMods();
      setStatus("Cleared all mods from game directory");
    } catch (err) {
      setStatus(null);
      setError(String(err));
    } finally {
      setBusyAction(null);
    }
  }

  async function openFolder(folder: Folder, pushToStack = true) {
    try {
      setIsLoadingFolder(true);
      setError(null);
      const content = await invoke<LibraryItem[]>("get_items", { folder });
      setItems(content);
      if (pushToStack) {
        setFolderStack((prev) => [...prev, folder]);
      }
    } catch (err) {
      setError(String(err));
    } finally {
      setIsLoadingFolder(false);
    }
  }

  async function handleRefresh() {
    if (!currentFolder) {
      await loadLibraryForConfig(appConfig);
      return;
    }
    await Promise.all([openFolder(currentFolder, false), refreshDeployedMods()]);
  }

  async function goBack() {
    if (folderStack.length <= 1 || isLoadingFolder) return;
    const nextStack = folderStack.slice(0, -1);
    const parentFolder = nextStack[nextStack.length - 1];
    setFolderStack(nextStack);
    await openFolder(parentFolder, false);
  }

  useEffect(() => {
    loadLibraryForConfig(DEFAULT_CONFIG);
  }, []);

  return (
    <main className="app">
      <header className="topbar">
        <div className="title-block">
          <span className="eyebrow">CYBERPUNK 2077 // MOD MANAGER</span>
          <h1>Mod Library</h1>
        </div>
        <div className="topbar-actions">
          <span className="deployed-counter">
            {deployedMods.size} Active
          </span>
          <button
            className="btn btn-danger"
            disabled={deployedMods.size === 0 || isBusy}
            onClick={handleClearAllMods}
          >
            {busyAction?.kind === "clear" ? (
              <span className="btn-busy">
                <span className="spinner" /> Clearing...
              </span>
            ) : (
              "Clear All Mods"
            )}
          </button>
          <button className="btn" disabled={isBusy} onClick={handleRefresh}>
            {isLoadingFolder ? (
              <span className="btn-busy">
                <span className="spinner" /> Loading
              </span>
            ) : (
              "Refresh"
            )}
          </button>
          <button
            className="btn"
            disabled={busyAction !== null}
            onClick={() => setShowSettings(true)}
          >
            Settings
          </button>
        </div>
      </header>

      <div className={`pathbar ${isBusy ? "pathbar-busy" : ""}`}>
        <button
          className="btn"
          disabled={folderStack.length <= 1 || isLoadingFolder}
          onClick={goBack}
        >
          ← Back
        </button>
        <span className="current-path">
          {currentFolder ? currentFolder.path : appConfig.base_path}
        </span>
        {isBusy && <div className="progress-line" />}
      </div>

      {error && (
        <div className="error-banner">
          <span>Rust Error: {error}</span>
          <button
            type="button"
            className="banner-dismiss"
            onClick={() => setError(null)}
            aria-label="Dismiss error"
          >
            ✕
          </button>
        </div>
      )}

      {status && (
        <div className="status-banner">
          <span className="banner-content">
            {busyAction !== null && <span className="spinner" />}
            <span>{status}</span>
          </span>
          {busyAction === null && (
            <button
              type="button"
              className="banner-dismiss"
              onClick={() => setStatus(null)}
              aria-label="Dismiss message"
            >
              ✕
            </button>
          )}
        </div>
      )}

      <ul className={`item-list ${isLoadingFolder ? "item-list-loading" : ""}`}>
        {isLoadingFolder && items.length === 0 && (
          <li className="empty-state">
            <span className="btn-busy">
              <span className="spinner" /> Scanning folder...
            </span>
          </li>
        )}

        {!isLoadingFolder && items.length === 0 && !error && (
          <li className="empty-state">No folders or mods found here.</li>
        )}

        {items.map((item) => {
          if (item.type === "folder") {
            return (
              <li
                key={item.path}
                className="item-row folder-row"
                onClick={() => {
                  if (!isLoadingFolder) {
                    openFolder({ name: item.name, path: item.path });
                  }
                }}
              >
                <span className="badge folder-badge">DIR</span>
                <span className="item-name">{item.name}</span>
                <span className="item-action">Open →</span>
              </li>
            );
          }

          const isInstalled = deployedMods.has(item.name);
          const isInstallingThis =
            busyAction?.kind === "install" && busyAction.modPath === item.path;
          const isUninstallingThis =
            busyAction?.kind === "uninstall" && busyAction.modPath === item.path;

          return (
            <li
              key={item.path}
              className={`item-row mod-row ${isInstalled ? "mod-row-installed" : ""}`}
            >
              <span className="badge mod-badge">
                {item.file_type.type.toUpperCase()}
              </span>
              <span className="item-name">{item.name}</span>
              {isInstalled && (
                <span className="badge installed-badge">INSTALLED</span>
              )}
              <div className="row-actions">
                <button
                  className={`btn ${isInstalled ? "" : "btn-accent"}`}
                  disabled={busyAction !== null}
                  onClick={() => handleInstallMod(item)}
                >
                  {isInstallingThis ? (
                    <span className="btn-busy">
                      <span className="spinner" /> Installing...
                    </span>
                  ) : isInstalled ? (
                    "Reinstall"
                  ) : (
                    "Install"
                  )}
                </button>
                {isInstalled && (
                  <button
                    className="btn btn-danger"
                    disabled={busyAction !== null}
                    onClick={() => handleUninstallMod(item)}
                  >
                    {isUninstallingThis ? (
                      <span className="btn-busy">
                        <span className="spinner" /> Removing...
                      </span>
                    ) : (
                      "Uninstall"
                    )}
                  </button>
                )}
              </div>
            </li>
          );
        })}
      </ul>

      {showSettings && (
        <SettingsModal
          config={appConfig}
          onSave={handleSaveSettings}
          onClose={() => setShowSettings(false)}
        />
      )}
    </main>
  );
}

export default App;
