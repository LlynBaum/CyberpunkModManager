import { FormEvent, useEffect, useState } from "react";
import { invokeCommand } from "../tauri";
import { AppConfig, Collection, formatModFileType, Mod } from "../types";
import { ConfirmModal } from "./ConfirmModal";
import { TextPromptModal } from "./TextPromptModal";

interface CollectionsViewProps {
  appConfig: AppConfig;
  collections: string[];
  initialSelectedName?: string | null;
  deployedMods: Set<string>;
  isBusy: boolean;
  onCreateCollection: (name: string) => Promise<void>;
  onRenameCollection: (oldName: string, newName: string) => Promise<boolean>;
  onDeleteCollection: (name: string) => Promise<void>;
  onRemoveModFromCollection: (collectionName: string, mod: Mod) => Promise<void>;
  onInstallCollection: (collection: Collection, clearFirst: boolean) => Promise<void>;
  onError: (msg: string) => void;
}

export function CollectionsView({
  appConfig,
  collections,
  initialSelectedName = null,
  deployedMods,
  isBusy,
  onCreateCollection,
  onRenameCollection,
  onDeleteCollection,
  onRemoveModFromCollection,
  onInstallCollection,
  onError,
}: CollectionsViewProps) {
  const [selectedName, setSelectedName] = useState<string | null>(
    initialSelectedName && collections.includes(initialSelectedName)
      ? initialSelectedName
      : collections[0] ?? null
  );
  const [activeCollection, setActiveCollection] = useState<Collection | null>(
    null
  );
  const [loadingDetail, setLoadingDetail] = useState(false);
  const [newPackName, setNewPackName] = useState("");
  const [showRenameModal, setShowRenameModal] = useState(false);
  const [showDeleteModal, setShowDeleteModal] = useState(false);

  useEffect(() => {
    if (initialSelectedName && collections.includes(initialSelectedName)) {
      setSelectedName(initialSelectedName);
    }
  }, [initialSelectedName, collections]);

  useEffect(() => {
    if (selectedName && collections.includes(selectedName)) return;
    setSelectedName(collections[0] ?? null);
  }, [collections, selectedName]);

  async function loadSelectedCollection(name: string) {
    try {
      setLoadingDetail(true);
      const data = await invokeCommand<Collection>("get_collection", {
        appConfig,
        collectionName: name,
      });
      setActiveCollection(data);
    } catch (err) {
      setActiveCollection(null);
      onError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoadingDetail(false);
    }
  }

  useEffect(() => {
    if (!selectedName) {
      setActiveCollection(null);
      return;
    }
    loadSelectedCollection(selectedName);
  }, [selectedName, appConfig]);

  async function handleCreate(e: FormEvent) {
    e.preventDefault();
    const trimmed = newPackName.trim();
    if (!trimmed) return;
    setNewPackName("");
    await onCreateCollection(trimmed);
    setSelectedName(trimmed);
  }

  async function handleRemoveMod(mod: Mod) {
    if (!selectedName) return;
    await onRemoveModFromCollection(selectedName, mod);
    await loadSelectedCollection(selectedName);
  }

  async function handleRename(newName: string) {
    if (!selectedName) return;
    const ok = await onRenameCollection(selectedName, newName);
    if (ok) {
      setSelectedName(newName);
    }
  }

  async function handleDelete() {
    if (!selectedName) return;
    await onDeleteCollection(selectedName);
  }

  const installedCount = activeCollection
    ? activeCollection.mods.filter((m) => deployedMods.has(m.name)).length
    : 0;

  return (
    <div className="collections-layout">
      <aside className="collections-sidebar">
        <div className="sidebar-header">
          <span className="eyebrow">MOD PACKS</span>
          <h2>Collections</h2>
        </div>

        <form className="sidebar-create-form" onSubmit={handleCreate}>
          <input
            type="text"
            className="field-input"
            value={newPackName}
            onChange={(e) => setNewPackName(e.target.value)}
            placeholder="New pack name..."
            disabled={isBusy}
            required
          />
          <button
            type="submit"
            className="btn btn-accent"
            disabled={isBusy || !newPackName.trim()}
          >
            + Create
          </button>
        </form>

        <ul className="collection-nav-list">
          {collections.length === 0 && (
            <li className="empty-state-small">No collections yet.</li>
          )}
          {collections.map((name) => (
            <li
              key={name}
              className={`collection-nav-item ${
                name === selectedName ? "collection-nav-active" : ""
              }`}
              onClick={() => setSelectedName(name)}
            >
              <span className="badge pack-badge">PACK</span>
              <span className="collection-nav-name">{name}</span>
            </li>
          ))}
        </ul>
      </aside>

      <section className="collection-detail">
        {!selectedName && (
          <div className="empty-state">
            Create a collection on the left, then add mods to it from your Mod
            Library!
          </div>
        )}

        {selectedName && loadingDetail && (
          <div className="empty-state">
            <span className="btn-busy">
              <span className="spinner" /> Loading "{selectedName}"...
            </span>
          </div>
        )}

        {selectedName && !loadingDetail && activeCollection && (
          <>
            <div className="collection-detail-header">
              <div>
                <span className="eyebrow">
                  {activeCollection.mods.length} MOD
                  {activeCollection.mods.length === 1 ? "" : "S"} //{" "}
                  {installedCount} ACTIVE
                </span>
                <h2>{activeCollection.name}</h2>
              </div>
              <div className="row-actions">
                <button
                  className="btn"
                  disabled={isBusy}
                  onClick={() => setShowRenameModal(true)}
                >
                  Rename
                </button>
                <button
                  className="btn btn-danger"
                  disabled={isBusy}
                  onClick={() => setShowDeleteModal(true)}
                >
                  Delete Pack
                </button>
                <button
                  className="btn"
                  disabled={isBusy || activeCollection.mods.length === 0}
                  onClick={() => onInstallCollection(activeCollection, false)}
                  title="Install all mods in this collection on top of currently active mods"
                >
                  Install Pack
                </button>
                <button
                  className="btn btn-accent"
                  disabled={isBusy || activeCollection.mods.length === 0}
                  onClick={() => onInstallCollection(activeCollection, true)}
                  title="Clear all active mods first, then install only this collection"
                >
                  Switch to Pack (Clean)
                </button>
              </div>
            </div>

            <ul className="item-list">
              {activeCollection.mods.length === 0 && (
                <li className="empty-state">
                  This collection is empty. Go to the{" "}
                  <strong>Mod Library</strong> tab and click{" "}
                  <strong>+ Pack</strong> on any mod to add it here!
                </li>
              )}

              {activeCollection.mods.map((mod) => {
                const isInstalled = deployedMods.has(mod.name);
                return (
                  <li
                    key={mod.path}
                    className={`item-row mod-row ${
                      isInstalled ? "mod-row-installed" : ""
                    }`}
                  >
                    <span className="badge mod-badge">
                      {formatModFileType(mod.file_type)}
                    </span>
                    <div className="mod-info-col">
                      <span className="item-name" title={mod.name}>
                        {mod.name}
                      </span>
                      <span className="mod-subpath" title={mod.path}>
                        {mod.path}
                      </span>
                    </div>
                    {isInstalled && (
                      <span className="badge installed-badge">INSTALLED</span>
                    )}
                    <button
                      className="btn btn-danger"
                      disabled={isBusy}
                      onClick={() => handleRemoveMod(mod)}
                    >
                      Remove
                    </button>
                  </li>
                );
              })}
            </ul>
          </>
        )}
      </section>

      {showRenameModal && selectedName && (
        <TextPromptModal
          eyebrow="COLLECTIONS // RENAME PACK"
          title={`Rename "${selectedName}"`}
          label="New Collection Name"
          initialValue={selectedName}
          submitLabel="Rename Pack"
          onSubmit={handleRename}
          onClose={() => setShowRenameModal(false)}
        />
      )}

      {showDeleteModal && selectedName && (
        <ConfirmModal
          eyebrow="DANGER // DELETE COLLECTION"
          title={`Delete "${selectedName}"?`}
          message={`This deletes the "${selectedName}" collection list. Your mod archives and currently installed mods will NOT be deleted.`}
          confirmLabel="Delete Collection"
          onConfirm={handleDelete}
          onClose={() => setShowDeleteModal(false)}
        />
      )}
    </div>
  );
}
