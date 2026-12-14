import { FormEvent, useState } from "react";
import { Folder } from "../types";

interface ImportModalProps {
  targetFolder: Folder;
  onImportPaths: (paths: string[]) => Promise<void>;
  onClose: () => void;
}

export function ImportModal({
  targetFolder,
  onImportPaths,
  onClose,
}: ImportModalProps) {
  const [archivePath, setArchivePath] = useState("");

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    const trimmed = archivePath.trim();
    if (!trimmed) return;
    onClose();
    await onImportPaths([trimmed]);
  }

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="modal-panel"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
        aria-labelledby="import-title"
      >
        <div className="modal-header">
          <div>
            <span className="eyebrow">LIBRARY // IMPORT ARCHIVE</span>
            <h2 id="import-title">Import Mod into "{targetFolder.name}"</h2>
          </div>
          <button type="button" className="btn" onClick={onClose}>
            ✕
          </button>
        </div>

        <div className="dropzone-box">
          <span className="dropzone-title">
            Drag & Drop .ZIP, .RAR, or .7Z files
          </span>
          <span className="dropzone-subtitle">
            Drop archives anywhere on the app window to move them into{" "}
            <code>{targetFolder.path}</code>
          </span>
        </div>

        <form className="settings-form" onSubmit={handleSubmit}>
          <label className="field">
            <span className="field-label">Or enter archive path manually</span>
            <input
              type="text"
              className="field-input"
              value={archivePath}
              onChange={(e) => setArchivePath(e.target.value)}
              placeholder="/home/darki/Downloads/MyMod.zip"
              required
            />
            <span className="field-hint">
              Note: Importing moves the archive from its current location into
              this library folder.
            </span>
          </label>

          <div className="modal-actions">
            <button type="button" className="btn" onClick={onClose}>
              Cancel
            </button>
            <button type="submit" className="btn btn-accent">
              Import Archive
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
