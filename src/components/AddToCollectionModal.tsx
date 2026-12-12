import { FormEvent, useState } from "react";
import { Mod } from "../types";

interface AddToCollectionModalProps {
  mod: Mod;
  collections: string[];
  onAddToExisting: (collectionName: string, mod: Mod) => Promise<void>;
  onCreateAndAdd: (collectionName: string, mod: Mod) => Promise<void>;
  onClose: () => void;
}

export function AddToCollectionModal({
  mod,
  collections,
  onAddToExisting,
  onCreateAndAdd,
  onClose,
}: AddToCollectionModalProps) {
  const [newName, setNewName] = useState("");

  async function handleCreateSubmit(e: FormEvent) {
    e.preventDefault();
    const trimmed = newName.trim();
    if (!trimmed) return;
    await onCreateAndAdd(trimmed, mod);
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
            <span className="eyebrow">COLLECTIONS // ADD MOD</span>
            <h2 id="add-collection-title">Add "{mod.name}"</h2>
          </div>
          <button type="button" className="btn" onClick={onClose}>
            ✕
          </button>
        </div>

        {collections.length > 0 ? (
          <div className="field">
            <span className="field-label">Select an existing collection</span>
            <ul className="folder-picker-list">
              {collections.map((name) => (
                <li
                  key={name}
                  className="item-row folder-row"
                  onClick={() => onAddToExisting(name, mod)}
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
