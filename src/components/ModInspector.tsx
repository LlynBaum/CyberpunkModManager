import { formatModFileType, Mod } from "../types";

interface ModInspectorProps {
  mod: Mod;
  isInstalled: boolean;
  collections: string[];
  isLoadingCollections: boolean;
  isBusy: boolean;
  onClose: () => void;
  onInstall: (mod: Mod) => void;
  onUninstall: (mod: Mod) => void;
  onUpdateArchive: (mod: Mod) => void;
  onAddToCollection: (mod: Mod) => void;
  onRemoveFromCollection: (collectionName: string, mod: Mod) => void;
  onOpenCollection: (collectionName: string) => void;
}

export function ModInspector({
  mod,
  isInstalled,
  collections,
  isLoadingCollections,
  isBusy,
  onClose,
  onInstall,
  onUninstall,
  onUpdateArchive,
  onAddToCollection,
  onRemoveFromCollection,
  onOpenCollection,
}: ModInspectorProps) {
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
