import { useEffect, useState } from "react";
import { invokeCommand } from "../tauri";
import { AppConfig, Folder, LibraryItem, Mod } from "../types";

interface MoveModModalProps {
  appConfig: AppConfig;
  mod: Mod;
  currentModFolder: Folder;
  onMove: (mod: Mod, targetFolder: Folder) => Promise<void>;
  onClose: () => void;
}

export function MoveModModal({
  appConfig,
  mod,
  currentModFolder,
  onMove,
  onClose,
}: MoveModModalProps) {
  const [browseStack, setBrowseStack] = useState<Folder[]>([]);
  const [subfolders, setSubfolders] = useState<Folder[]>([]);
  const [loading, setLoading] = useState(true);
  const [modalError, setModalError] = useState<string | null>(null);

  const activeFolder = browseStack[browseStack.length - 1];
  const isSameFolder =
    activeFolder !== undefined && activeFolder.path === currentModFolder.path;

  async function loadSubfolders(folder: Folder, nextStack: Folder[]) {
    try {
      setLoading(true);
      setModalError(null);
      const items = await invokeCommand<LibraryItem[]>("get_items", { folder });
      const dirs = items
        .filter((i): i is Extract<LibraryItem, { type: "folder" }> => i.type === "folder")
        .map((i) => ({ name: i.name, path: i.path }));
      setSubfolders(dirs);
      setBrowseStack(nextStack);
    } catch (err) {
      setModalError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    async function init() {
      try {
        const root = await invokeCommand<Folder>("get_root_folder", { appConfig });
        await loadSubfolders(root, [root]);
      } catch (err) {
        setModalError(err instanceof Error ? err.message : String(err));
        setLoading(false);
      }
    }
    init();
  }, [appConfig]);

  async function handleGoUp() {
    if (browseStack.length <= 1 || loading) return;
    const nextStack = browseStack.slice(0, -1);
    await loadSubfolders(nextStack[nextStack.length - 1], nextStack);
  }

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="modal-panel"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-labelledby="move-title"
      >
        <div className="modal-header">
          <div>
            <span className="eyebrow">LIBRARY // ORGANIZE</span>
            <h2 id="move-title">Move "{mod.name}"</h2>
          </div>
          <button type="button" className="btn" onClick={onClose}>
            ✕
          </button>
        </div>

        <div className="pathbar">
          <button
            type="button"
            className="btn"
            disabled={browseStack.length <= 1 || loading}
            onClick={handleGoUp}
          >
            ← Up
          </button>
          <span className="current-path">
            {activeFolder ? activeFolder.path : "Loading..."}
          </span>
        </div>

        {modalError && <div className="error-banner">{modalError}</div>}

        <ul className="folder-picker-list">
          {loading && (
            <li className="empty-state">
              <span className="btn-busy">
                <span className="spinner" /> Loading folders...
              </span>
            </li>
          )}

          {!loading && subfolders.length === 0 && (
            <li className="empty-state">No subfolders inside this directory.</li>
          )}

          {!loading &&
            subfolders.map((dir) => (
              <li
                key={dir.path}
                className="item-row folder-row"
                onClick={() => loadSubfolders(dir, [...browseStack, dir])}
              >
                <span className="badge folder-badge">DIR</span>
                <span className="item-name">{dir.name}</span>
                <span className="item-action">Browse →</span>
              </li>
            ))}
        </ul>

        <div className="modal-actions">
          <button type="button" className="btn" onClick={onClose}>
            Cancel
          </button>
          <button
            type="button"
            className="btn btn-accent"
            disabled={!activeFolder || isSameFolder || loading}
            onClick={() => {
              if (activeFolder) {
                onMove(mod, activeFolder);
              }
            }}
          >
            {isSameFolder
              ? "Already in this folder"
              : `Move to "${activeFolder?.name ?? "..."}"`}
          </button>
        </div>
      </div>
    </div>
  );
}
