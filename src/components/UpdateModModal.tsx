import { FormEvent, useState } from "react";
import { Mod } from "../types";

interface UpdateModModalProps {
  mod: Mod;
  isInstalled: boolean;
  onUpdate: (existingMod: Mod, newArchivePath: string) => Promise<void>;
  onClose: () => void;
}

export function UpdateModModal({
  mod,
  isInstalled,
  onUpdate,
  onClose,
}: UpdateModModalProps) {
  const [archivePath, setArchivePath] = useState("");

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    const trimmed = archivePath.trim();
    if (!trimmed) return;
    onClose();
    await onUpdate(mod, trimmed);
  }

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="modal-panel"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-labelledby="update-mod-title"
      >
        <div className="modal-header">
          <div>
            <span className="eyebrow">LIBRARY // UPDATE ARCHIVE</span>
            <h2 id="update-mod-title">Replace "{mod.name}"</h2>
          </div>
          <button type="button" className="btn" onClick={onClose}>
            ✕
          </button>
        </div>

        <div className="dropzone-box">
          <span className="dropzone-title">
            Drag & Drop the new .ZIP, .RAR, or .7Z archive
          </span>
          <span className="dropzone-subtitle">
            Drop the updated mod file anywhere on this window to replace{" "}
            <code>{mod.name}</code>
          </span>
        </div>

        <div className="modal-note">
          {isInstalled ? (
            <>
              <strong>Currently Installed:</strong> Updating this archive will{" "}
              <strong>automatically replace the active installation</strong> in
              your game folder (uninstall old → install new), keep the name{" "}
              <code>{mod.name}</code>, and preserve all collection memberships.
            </>
          ) : (
            <>
              Replaces the old archive with the new one while keeping the name{" "}
              <code>{mod.name}</code> and all collection memberships.{" "}
              <em>
                (If a mod is installed when updated, its deployed files in the
                game folder are replaced automatically too.)
              </em>
            </>
          )}
        </div>

        <form className="settings-form" onSubmit={handleSubmit}>
          <label className="field">
            <span className="field-label">Or enter new archive path manually</span>
            <input
              type="text"
              className="field-input"
              value={archivePath}
              onChange={(e) => setArchivePath(e.target.value)}
              placeholder="/home/darki/Downloads/UpdatedMod.zip"
              required
            />
            <span className="field-hint">
              The new archive will be moved from its current location into{" "}
              <code>{mod.path}</code>&apos;s folder.
            </span>
          </label>

          <div className="modal-actions">
            <button type="button" className="btn" onClick={onClose}>
              Cancel
            </button>
            <button type="submit" className="btn btn-accent">
              Update Archive
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
