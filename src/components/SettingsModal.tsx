import { FormEvent, useState } from "react";
import { AppConfig } from "../types";

interface SettingsModalProps {
  config: AppConfig | null;
  isFirstRun?: boolean;
  isSaving?: boolean;
  errorMessage?: string | null;
  onSave: (nextConfig: AppConfig) => Promise<void>;
  onClose: () => void;
}

export function SettingsModal({
  config,
  isFirstRun = false,
  isSaving = false,
  errorMessage = null,
  onSave,
  onClose,
}: SettingsModalProps) {
  const [gamePath, setGamePath] = useState(config?.game_path ?? "");
  const [basePath, setBasePath] = useState(config?.base_path ?? "");

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    await onSave({
      game_path: gamePath.trim(),
      base_path: basePath.trim(),
    });
  }

  return (
    <div
      className="modal-backdrop"
      onClick={() => {
        if (!isFirstRun && !isSaving) onClose();
      }}
    >
      <div
        className="modal-panel"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-labelledby="settings-title"
      >
        <div className="modal-header">
          <div>
            <span className="eyebrow">
              {isFirstRun ? "FIRST LAUNCH // SETUP" : "SYSTEM // CONFIGURATION"}
            </span>
            <h2 id="settings-title">
              {isFirstRun ? "Configure Paths" : "Settings"}
            </h2>
          </div>
          {!isFirstRun && (
            <button
              type="button"
              className="btn"
              disabled={isSaving}
              onClick={onClose}
            >
              ✕
            </button>
          )}
        </div>

        {isFirstRun && (
          <div className="modal-note">
            Set your Cyberpunk 2077 installation folder and your Mods Library
            folder to get started.
          </div>
        )}

        {errorMessage && (
          <div className="error-banner">
            <span>Rust Error: {errorMessage}</span>
          </div>
        )}

        <form className="settings-form" onSubmit={handleSubmit}>
          <label className="field">
            <span className="field-label">Cyberpunk 2077 Game Directory</span>
            <input
              type="text"
              className="field-input"
              value={gamePath}
              onChange={(e) => setGamePath(e.target.value)}
              placeholder="/path/to/Steam/steamapps/common/Cyberpunk 2077/"
              disabled={isSaving}
              required
            />
            <span className="field-hint">
              Root game folder (where archive/, r6/, bin/, red4ext/ live).
            </span>
          </label>

          <label className="field">
            <span className="field-label">Mods Library Directory</span>
            <input
              type="text"
              className="field-input"
              value={basePath}
              onChange={(e) => setBasePath(e.target.value)}
              placeholder="/path/to/Cyberpunk Mods/"
              disabled={isSaving}
              required
            />
            <span className="field-hint">
              Folder containing your organized mod archives (.zip / .rar).
            </span>
          </label>

          <div className="modal-actions">
            {!isFirstRun && (
              <button
                type="button"
                className="btn"
                disabled={isSaving}
                onClick={onClose}
              >
                Cancel
              </button>
            )}
            <button
              type="submit"
              className="btn btn-accent"
              disabled={isSaving || !gamePath.trim() || !basePath.trim()}
            >
              {isSaving ? (
                <span className="btn-busy">
                  <span className="spinner" /> Saving...
                </span>
              ) : (
                "Save Settings"
              )}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
