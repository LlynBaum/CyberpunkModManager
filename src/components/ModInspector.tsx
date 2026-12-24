import { FormEvent, useEffect, useState } from "react";
import { getNexusUrlForMod, parseNexusIdInput } from "../nexus";
import { formatModFileType, Mod } from "../types";

interface ModInspectorProps {
  mod: Mod;
  isInstalled: boolean;
  savedNexusId?: string;
  collections: string[];
  isLoadingCollections: boolean;
  isBusy: boolean;
  onClose: () => void;
  onInstall: (mod: Mod) => void;
  onUninstall: (mod: Mod) => void;
  onUpdateArchive: (mod: Mod) => void;
  onOpenOnNexus: (mod: Mod) => void;
  onSaveNexusId: (modName: string, nexusId: string | null) => Promise<void>;
  onScanNexusId: (mod: Mod) => void;
  onAddToCollection: (mod: Mod) => void;
  onRemoveFromCollection: (collectionName: string, mod: Mod) => void;
  onOpenCollection: (collectionName: string) => void;
}

export function ModInspector({
  mod,
  isInstalled,
  savedNexusId,
  collections,
  isLoadingCollections,
  isBusy,
  onClose,
  onInstall,
  onUninstall,
  onUpdateArchive,
  onOpenOnNexus,
  onSaveNexusId,
  onScanNexusId,
  onAddToCollection,
  onRemoveFromCollection,
  onOpenCollection,
}: ModInspectorProps) {
  const nexus = getNexusUrlForMod(mod.name, savedNexusId);
  const [isEditingId, setIsEditingId] = useState(false);
  const [idInput, setIdInput] = useState(savedNexusId ?? nexus.modId ?? "");
  const [idError, setIdError] = useState<string | null>(null);

  useEffect(() => {
    setIsEditingId(false);
    setIdInput(savedNexusId ?? nexus.modId ?? "");
    setIdError(null);
  }, [mod.path, savedNexusId]);

  async function handleSubmitNexusId(e: FormEvent) {
    e.preventDefault();
    const trimmed = idInput.trim();
    if (!trimmed) {
      await onSaveNexusId(mod.name, null);
      setIsEditingId(false);
      return;
    }

    const parsed = parseNexusIdInput(trimmed);
    if (!parsed) {
      setIdError("Enter a numeric Mod ID (e.g. 107) or paste a Nexus Mod URL.");
      return;
    }

    setIdError(null);
    await onSaveNexusId(mod.name, parsed);
    setIsEditingId(false);
  }

  return (
    <aside className="inspector-sidebar" aria-label="Mod details">
      <div className="inspector-header">
        <div className="inspector-title-wrap">
          <div className="inspector-badges">
            <span className="badge mod-badge">
              {formatModFileType(mod.file_type)}
            </span>
            {isInstalled && (
              <span className="badge installed-badge">INSTALLED</span>
            )}
          </div>
          <h2 className="inspector-title" title={mod.name}>
            {mod.name}
          </h2>
        </div>
        <button
          type="button"
          className="btn btn-icon"
          onClick={onClose}
          title="Close details"
        >
          ✕
        </button>
      </div>

      <div className="inspector-section">
        <span className="eyebrow">ARCHIVE PATH</span>
        <div className="inspector-path" title={mod.path}>
          {mod.path}
        </div>
      </div>

      <div className="inspector-section">
        <div className="inspector-section-header">
          <span className="eyebrow">NEXUS MOD ID</span>
          {!isEditingId && (
            <div className="inspector-section-actions">
              <button
                type="button"
                className="btn btn-sm"
                disabled={isBusy}
                onClick={() => onScanNexusId(mod)}
                title="Scan archive filename for Nexus Mod ID"
              >
                Scan
              </button>
              <button
                type="button"
                className="btn btn-sm"
                disabled={isBusy}
                onClick={() => {
                  setIdInput(savedNexusId ?? nexus.modId ?? "");
                  setIdError(null);
                  setIsEditingId(true);
                }}
              >
                {savedNexusId ? "Edit" : "Set ID"}
              </button>
            </div>
          )}
        </div>

        {isEditingId ? (
          <form className="nexus-id-form" onSubmit={handleSubmitNexusId}>
            <input
              type="text"
              className="field-input"
              value={idInput}
              onChange={(e) => {
                setIdError(null);
                setIdInput(e.target.value);
              }}
              placeholder="ID (e.g. 107) or Nexus URL..."
              autoFocus
            />
            {idError && <span className="nexus-id-error">{idError}</span>}
            <div className="nexus-id-actions">
              <button
                type="submit"
                className="btn btn-sm btn-accent"
                disabled={isBusy}
              >
                Save
              </button>
              {savedNexusId && (
                <button
                  type="button"
                  className="btn btn-sm btn-danger"
                  disabled={isBusy}
                  onClick={async () => {
                    await onSaveNexusId(mod.name, null);
                    setIsEditingId(false);
                  }}
                >
                  Clear
                </button>
              )}
              <button
                type="button"
                className="btn btn-sm"
                onClick={() => {
                  setIsEditingId(false);
                  setIdError(null);
                }}
              >
                Cancel
              </button>
            </div>
          </form>
        ) : (
          <div className="nexus-id-display">
            {nexus.modId ? (
              <>
                <span className="nexus-id-value">#{nexus.modId}</span>
                <span className="nexus-id-source">
                  {nexus.source === "saved" ? "Saved" : "Detected from filename"}
                </span>
              </>
            ) : (
              <span className="nexus-id-empty">Not linked (uses search)</span>
            )}
          </div>
        )}
      </div>

      <div className="inspector-actions">
        <button
          type="button"
          className={`btn ${isInstalled ? "" : "btn-accent"}`}
          disabled={isBusy}
          onClick={() => onInstall(mod)}
        >
          {isInstalled ? "Reinstall" : "Install"}
        </button>
        {isInstalled && (
          <button
            type="button"
            className="btn btn-danger"
            disabled={isBusy}
            onClick={() => onUninstall(mod)}
          >
            Uninstall
          </button>
        )}
        <button
          type="button"
          className="btn inspector-update-btn"
          disabled={isBusy}
          onClick={() => onUpdateArchive(mod)}
        >
          ↻ Update Archive...
        </button>
        <button
          type="button"
          className="btn inspector-nexus-btn"
          onClick={() => onOpenOnNexus(mod)}
          title={nexus.url}
        >
          {nexus.label}
        </button>
      </div>

      <div className="inspector-collections">
        <div className="inspector-section-header">
          <span className="eyebrow">
            IN COLLECTIONS ({isLoadingCollections ? "…" : collections.length})
          </span>
          <button
            type="button"
            className="btn btn-sm"
            disabled={isBusy}
            onClick={() => onAddToCollection(mod)}
          >
            + Add
          </button>
        </div>

        <ul className="inspector-collection-list">
          {isLoadingCollections && (
            <li className="empty-state-small">
              <span className="btn-busy">
                <span className="spinner" /> Loading collections...
              </span>
            </li>
          )}

          {!isLoadingCollections && collections.length === 0 && (
            <li className="empty-state-small">
              Not in any collection yet.
            </li>
          )}

          {!isLoadingCollections &&
            collections.map((name) => (
              <li key={name} className="inspector-collection-row">
                <button
                  type="button"
                  className="inspector-collection-link"
                  onClick={() => onOpenCollection(name)}
                  title={`Open "${name}" in Collections`}
                >
                  <span className="badge pack-badge">PACK</span>
                  <span className="collection-nav-name">{name}</span>
                </button>
                <button
                  type="button"
                  className="banner-dismiss inspector-remove-btn"
                  disabled={isBusy}
                  onClick={() => onRemoveFromCollection(name, mod)}
                  title={`Remove from "${name}"`}
                  aria-label={`Remove from ${name}`}
                >
                  ✕
                </button>
              </li>
            ))}
        </ul>
      </div>
    </aside>
  );
}
