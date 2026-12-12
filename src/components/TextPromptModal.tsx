import { FormEvent, useState } from "react";

interface TextPromptModalProps {
  eyebrow: string;
  title: string;
  label: string;
  initialValue?: string;
  placeholder?: string;
  submitLabel: string;
  hint?: string;
  onSubmit: (value: string) => Promise<void>;
  onClose: () => void;
}

export function TextPromptModal({
  eyebrow,
  title,
  label,
  initialValue = "",
  placeholder = "",
  submitLabel,
  hint,
  onSubmit,
  onClose,
}: TextPromptModalProps) {
  const [value, setValue] = useState(initialValue);
  const [validationError, setValidationError] = useState<string | null>(null);

  const trimmed = value.trim();

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    if (!trimmed) return;
    if (trimmed.includes("/") || trimmed.includes("\\")) {
      setValidationError("Name cannot contain '/' or '\\' characters.");
      return;
    }
    if (trimmed === "." || trimmed === "..") {
      setValidationError("Invalid name.");
      return;
    }
    onClose();
    await onSubmit(trimmed);
  }

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="modal-panel"
        onClick={(e) => e.stopPropagation()}
        role="dialog"
        aria-modal="true"
      >
        <div className="modal-header">
          <div>
            <span className="eyebrow">{eyebrow}</span>
            <h2>{title}</h2>
          </div>
          <button type="button" className="btn" onClick={onClose}>
            ✕
          </button>
        </div>

        {validationError && (
          <div className="error-banner">
            <span>{validationError}</span>
          </div>
        )}

        <form className="settings-form" onSubmit={handleSubmit}>
          <label className="field">
            <span className="field-label">{label}</span>
            <input
              type="text"
              className="field-input"
              value={value}
              onChange={(e) => {
                setValidationError(null);
                setValue(e.target.value);
              }}
              placeholder={placeholder}
              autoFocus
              required
            />
            {hint && <span className="field-hint">{hint}</span>}
          </label>

          <div className="modal-actions">
            <button type="button" className="btn" onClick={onClose}>
              Cancel
            </button>
            <button
              type="submit"
              className="btn btn-accent"
              disabled={!trimmed || trimmed === initialValue}
            >
              {submitLabel}
            </button>
          </div>
        </form>
      </div>
    </div>
  );
}
