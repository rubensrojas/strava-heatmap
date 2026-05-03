import type { ImportSummary, SummaryStats } from "../types";

type SettingsModalProps = {
  isOpen: boolean;
  summary: SummaryStats | null;
  importSummary: ImportSummary | null;
  isImporting: boolean;
  isResetting: boolean;
  onImport: () => void;
  onReset: () => void;
  onClose: () => void;
};

export function SettingsModal({
  isOpen,
  summary,
  importSummary,
  isImporting,
  isResetting,
  onImport,
  onReset,
  onClose,
}: SettingsModalProps) {
  if (!isOpen) return null;

  const lastImport = importSummary ?? summary?.lastImport;

  return (
    <div className="modal-backdrop" role="presentation" onClick={onClose}>
      <section
        className="activity-modal settings-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="settings-modal-title"
        onClick={(event) => event.stopPropagation()}
      >
        <button className="modal-close" type="button" onClick={onClose} aria-label="Close">
          x
        </button>
        <p className="eyebrow">Configuration</p>
        <h2 id="settings-modal-title">Data settings</h2>
        <p className="modal-date">
          Manage the local Strava archive stored on this device.
        </p>

        <div className="settings-status">
          <span>Local database</span>
          <strong>{summary?.hasData ? "Imported" : "Empty"}</strong>
        </div>

        {lastImport ? (
          <div className="settings-summary">
            <span>{lastImport.activitiesImported} activities imported</span>
            <span>{lastImport.unsupportedFiles} unsupported files</span>
            <span>{lastImport.pointsImported.toLocaleString()} GPS points</span>
          </div>
        ) : null}

        <div className="settings-actions">
          <button
            className="button button-primary"
            type="button"
            onClick={onImport}
            disabled={isImporting || isResetting}
          >
            {isImporting ? "Importing..." : "Import Strava zip"}
          </button>
          <button
            className="button button-ghost button-danger"
            type="button"
            onClick={onReset}
            disabled={isImporting || isResetting || !summary?.hasData}
          >
            {isResetting ? "Resetting..." : "Reset local data"}
          </button>
        </div>

        {isImporting || isResetting ? <span className="settings-progress" /> : null}
      </section>
    </div>
  );
}
