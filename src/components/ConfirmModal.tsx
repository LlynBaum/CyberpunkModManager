interface ConfirmModalProps {
  eyebrow: string;
  title: string;
  message: string;
  confirmLabel: string;
  variant?: "danger" | "accent";
  onConfirm: () => Promise<void>;
  onClose: () => void;
}

export function ConfirmModal({
  eyebrow,
  title,
  message,
  confirmLabel,
  variant = "danger",
  onConfirm,
  onClose,
}: ConfirmModalProps) {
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

        <p className="confirm-message">{message}</p>

        <div className="modal-actions">
          <button type="button" className="btn" onClick={onClose}>
            Cancel
          </button>
          <button
            type="button"
            className={`btn ${variant === "accent" ? "btn-accent" : "btn-danger"}`}
            onClick={async () => {
              onClose();
              await onConfirm();
            }}
          >
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
