import type { ImportSummary } from "../types";

type ImportDropzoneProps = {
  status: "empty" | "importing" | "error" | "result";
  error: string | null;
  summary: ImportSummary | null;
  onSelectArchive: () => void;
};

export function ImportDropzone({
  status,
  error,
  summary,
  onSelectArchive,
}: ImportDropzoneProps) {
  const isImporting = status === "importing";

  return (
    <main className="import-screen">
      <section className="import-hero" aria-labelledby="import-title">
        <div className="brand-mark">SH</div>
        <p className="eyebrow">Local Strava archive visualizer</p>
        <h1 id="import-title">Strava Heatmap</h1>
        <p className="import-copy">
          Import your Strava export zip. Routes stay on this machine, then become
          a private heatmap of the places you have trained.
        </p>

        <button
          className={`dropzone ${isImporting ? "dropzone-importing" : ""}`}
          type="button"
          onClick={onSelectArchive}
          disabled={isImporting}
        >
          <span className="dropzone-rule" />
          <span className="dropzone-title">
            {isImporting ? "Importing archive" : "Choose Strava export zip"}
          </span>
          <span className="dropzone-detail">
            {isImporting
              ? "Parsing GPX files and replacing the local database."
              : "The MVP imports GPX activities and reports unsupported files."}
          </span>
          {isImporting ? <span className="progress-bar" /> : null}
        </button>

        {isImporting ? (
          <div className="import-loader" role="status" aria-live="polite">
            <div className="import-loader-ring" />
            <div>
              <strong>Preparing your private heatmap</strong>
              <span>Opening the archive, reading activities, and writing local SQLite data.</span>
            </div>
          </div>
        ) : null}

        {!isImporting ? (
          <section className="export-instructions" aria-labelledby="export-instructions-title">
            <div className="panel-heading">
              <span id="export-instructions-title">Getting your Strava export</span>
              <span>One-time setup</span>
            </div>
            <ol>
              <li>Open Strava in your browser and sign in.</li>
              <li>Go to Settings, then My Account.</li>
              <li>Find Download or Delete Your Account and request your archive.</li>
              <li>When Strava emails the export, download the zip file.</li>
              <li>Return here and choose that zip. No upload happens.</li>
            </ol>
          </section>
        ) : null}

        {error ? <p className="import-error">{error}</p> : null}

        {summary ? (
          <div className="import-result">
            <span>{summary.activitiesImported} activities imported</span>
            <span>{summary.unsupportedFiles} unsupported</span>
            <span>{summary.pointsImported.toLocaleString()} points</span>
          </div>
        ) : null}
      </section>
    </main>
  );
}
