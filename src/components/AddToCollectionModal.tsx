import { FormEvent, useState } from "react";
import { Folder, Mod } from "../types";

export type CollectionTarget =
  | { kind: "mod"; mod: Mod }
  | { kind: "folder"; folder: Folder };

interface AddToCollectionModalProps {
  target: CollectionTarget;
  collections: string[];
  onSelectExisting: (collectionName: string, target: CollectionTarget) => void;
  onCreateAndSelect: (collectionName: string, target: CollectionTarget) => void;
  onClose: () => void;
}

export function AddToCollectionModal({
  target,
  collections,
  onSelectExisting,
  onCreateAndSelect,
  onClose,
}: AddToCollectionModalProps) {
  const [newName, setNewName] = useState("");
  const targetName =
    target.kind === "mod" ? target.mod.name : target.folder.name;
  const isFolder = target.kind === "folder";

  function handleCreateSubmit(e: FormEvent) {
    e.preventDefault();
    const trimmed = newName.trim();
    if (!trimmed) return;
    onCreateAndSelect(trimmed, target);
  }

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="modal-panel"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-labelledby="add-collection-title"
      >
        <div className="modal-header">
          <div>
            <span className="eyebrow">
              {isFolder
                ? "COLLECTIONS // ADD ENTIRE FOLDER"
                : "COLLECTIONS // ADD MOD"}
            </span>
            <h2 id="add-collection-title">
              Add {isFolder ? `Folder "${targetName}"` : `"${targetName}"`}
            </h2>
          </div>
          <button type="button" className="btn" onClick={onClose}>
            ✕
          </button>
        </div>

        {isFolder && (
          <div className="modal-note">
            Note: Choosing a collection will prompt for confirmation before
            recursively adding every mod inside "{targetName}" (and its
            subfolders).
          </div>
        )}

        {collections.length > 0 ? (
          <div className="field">
            <span className="field-label">Select an existing collection</span>
            <ul className="folder-picker-list">
              {collections.map((name) => (
                <li
                  key={name}
                  className="item-row folder-row"
                  onClick={() => onSelectExisting(name, target)}
                >
                  <span className="badge pack-badge">PACK</span>
                  <span className="item-name">{name}</span>
                  <span className="item-action">+ Add →</span>
                </li>
              ))}
            </ul>
          </div>
        ) : (
          <div className="empty-state">
            No collections created yet. Create your first one below!
          </div>
        )}

        <form className="inline-create-form" onSubmit={handleCreateSubmit}>
          <input
            type="text"
            className="field-input"
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
            placeholder="New collection name (e.g. Streetkid 2.51)..."
            required
          />
          <button type="submit" className="btn btn-accent">
            Create & Add
          </button>
        </form>
      </div>
    </div>
  );
}
