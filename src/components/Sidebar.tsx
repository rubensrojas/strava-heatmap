import { formatDate, formatDistance, formatDuration, formatElevation } from "../lib/format";
import type { ActivityListItem, SummaryStats } from "../types";

type SidebarProps = {
  summary: SummaryStats | null;
  activities: ActivityListItem[];
  selectedActivityId: number | null;
  onOpenSettings: () => void;
  onSelectActivity: (activity: ActivityListItem) => void;
  onActivityHover: (activityId: number | null) => void;
};

export function Sidebar({
  summary,
  activities,
  selectedActivityId,
  onOpenSettings,
  onSelectActivity,
  onActivityHover,
}: SidebarProps) {
  return (
    <aside className="sidebar">
      <header className="sidebar-header">
        <div>
          <p className="eyebrow">Private training atlas</p>
          <h1>Strava Heatmap</h1>
        </div>
        <button
          className="icon-button settings-button"
          type="button"
          aria-label="Open settings"
          onClick={onOpenSettings}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M12 15.5a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7Z" />
            <path d="M19.4 15a1.8 1.8 0 0 0 .36 1.98l.04.04a2.15 2.15 0 0 1-3.04 3.04l-.04-.04a1.8 1.8 0 0 0-1.98-.36 1.8 1.8 0 0 0-1.1 1.66V21.4a2.15 2.15 0 0 1-4.3 0v-.08a1.8 1.8 0 0 0-1.1-1.66 1.8 1.8 0 0 0-1.98.36l-.04.04a2.15 2.15 0 0 1-3.04-3.04l.04-.04A1.8 1.8 0 0 0 4.6 15a1.8 1.8 0 0 0-1.66-1.1H2.85a2.15 2.15 0 0 1 0-4.3h.08A1.8 1.8 0 0 0 4.6 8.5a1.8 1.8 0 0 0-.36-1.98l-.04-.04a2.15 2.15 0 0 1 3.04-3.04l.04.04A1.8 1.8 0 0 0 9.25 3.84a1.8 1.8 0 0 0 1.1-1.66V2.1a2.15 2.15 0 0 1 4.3 0v.08a1.8 1.8 0 0 0 1.1 1.66 1.8 1.8 0 0 0 1.98-.36l.04-.04a2.15 2.15 0 0 1 3.04 3.04l-.04.04a1.8 1.8 0 0 0-.36 1.98 1.8 1.8 0 0 0 1.66 1.1h.08a2.15 2.15 0 0 1 0 4.3h-.08A1.8 1.8 0 0 0 19.4 15Z" />
          </svg>
        </button>
      </header>

      <section className="stat-grid" aria-label="Activity summary">
        <Stat label="Activities" value={summary?.totalActivities.toLocaleString() ?? "0"} />
        <Stat label="Distance" value={formatDistance(summary?.totalDistanceM)} />
        <Stat label="Moving time" value={formatDuration(summary?.totalMovingTimeS)} />
        <Stat label="Elevation" value={formatElevation(summary?.totalElevationGainM)} />
      </section>

      <section className="sidebar-panel archive-panel">
        <div className="panel-heading">
          <span>Archive</span>
          <span>{summary?.totalPoints.toLocaleString() ?? "0"} points</span>
        </div>
        <p className="range-copy">
          {summary?.earliestActivity && summary.latestActivity
            ? `${formatDate(summary.earliestActivity)} to ${formatDate(summary.latestActivity)}`
            : "No imported activity range yet."}
        </p>
        {summary?.lastImport ? (
          <p className="range-copy">
            Last import: {summary.lastImport.activitiesImported} imported,{" "}
            {summary.lastImport.unsupportedFiles} unsupported.
          </p>
        ) : null}
      </section>

      <section className="activity-section">
        <div className="panel-heading">
          <span>Visible activities</span>
          <span>{activities.length}</span>
        </div>
        <div className="activity-list">
          {activities.length === 0 ? (
            <div className="activity-list-empty">No visible activities in this map view.</div>
          ) : null}
          {activities.map((activity) => (
            <button
              className={`activity-item ${
                selectedActivityId === activity.id ? "activity-item-active" : ""
              }`}
              type="button"
              key={activity.id}
              onClick={() => onSelectActivity(activity)}
              onPointerEnter={() => onActivityHover(activity.id)}
              onPointerLeave={() => onActivityHover(null)}
            >
              <span className="activity-date">{formatDate(activity.startTime)}</span>
              <strong>{activity.name}</strong>
              <span>
                {activity.sportType} / {formatDistance(activity.distanceM)} /{" "}
                {formatDuration(activity.movingTimeS ?? activity.elapsedTimeS)}
              </span>
            </button>
          ))}
        </div>
      </section>
    </aside>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
