import {
  formatDateTime,
  formatDistance,
  formatDuration,
  formatElevation,
  formatHeartRate,
  formatPace,
} from "../lib/format";
import type { ActivityListItem } from "../types";

type ActivityModalProps = {
  activity: ActivityListItem | null;
  onClose: () => void;
};

export function ActivityModal({ activity, onClose }: ActivityModalProps) {
  if (!activity) return null;
  const isRun = activity.sportType.toLowerCase().includes("run");

  return (
    <div className="modal-backdrop" role="presentation" onClick={onClose}>
      <section
        className="activity-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="activity-modal-title"
        onClick={(event) => event.stopPropagation()}
      >
        <button className="modal-close" type="button" onClick={onClose} aria-label="Close">
          x
        </button>
        <p className="eyebrow">{activity.sportType}</p>
        <h2 id="activity-modal-title">{activity.name}</h2>
        <p className="modal-date">{formatDateTime(activity.startTime)}</p>

        <div className="modal-stats">
          <Metric label="Distance" value={formatDistance(activity.distanceM)} />
          {isRun ? (
            <Metric
              label="Pace"
              value={formatPace(activity.movingTimeS ?? activity.elapsedTimeS, activity.distanceM)}
            />
          ) : null}
          <Metric
            label="Moving time"
            value={formatDuration(activity.movingTimeS ?? activity.elapsedTimeS)}
          />
          <Metric label="Elevation" value={formatElevation(activity.elevationGainM)} />
          {isRun ? (
            <Metric label="Avg HR" value={formatHeartRate(activity.averageHeartRate)} />
          ) : null}
          {isRun ? <Metric label="Max HR" value={formatHeartRate(activity.maxHeartRate)} /> : null}
          <Metric label="GPS points" value={activity.pointCount.toLocaleString()} />
        </div>

        <dl className="source-list">
          <div>
            <dt>Strava ID</dt>
            <dd>{activity.stravaId}</dd>
          </div>
          <div>
            <dt>Source file</dt>
            <dd>{activity.sourceFilename}</dd>
          </div>
        </dl>
      </section>
    </div>
  );
}

function Metric({ label, value }: { label: string; value: string }) {
  return (
    <div className="modal-metric">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
