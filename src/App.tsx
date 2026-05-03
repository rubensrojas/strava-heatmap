import { useCallback, useEffect, useMemo, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import "maplibre-gl/dist/maplibre-gl.css";
import "./App.css";
import { ActivityModal } from "./components/ActivityModal";
import { HeatmapMap } from "./components/HeatmapMap";
import { ImportDropzone } from "./components/ImportDropzone";
import { SettingsModal } from "./components/SettingsModal";
import { Sidebar } from "./components/Sidebar";
import {
  getActivityDetail,
  getAppStatus,
  getHeatPoints,
  getLatestActivities,
  getRoutes,
  getSummary,
  importStravaArchive,
  resetData,
} from "./lib/tauri";
import type {
  ActivityListItem,
  HeatPoint,
  ImportSummary,
  RoutePayload,
  SummaryStats,
} from "./types";

type AppView = "loading" | "empty" | "importing" | "ready" | "error";

function waitForNextPaint() {
  return new Promise<void>((resolve) => {
    requestAnimationFrame(() => {
      requestAnimationFrame(() => resolve());
    });
  });
}

function sleep(ms: number) {
  return new Promise<void>((resolve) => window.setTimeout(resolve, ms));
}

function App() {
  const [view, setView] = useState<AppView>("loading");
  const [summary, setSummary] = useState<SummaryStats | null>(null);
  const [importSummary, setImportSummary] = useState<ImportSummary | null>(null);
  const [activities, setActivities] = useState<ActivityListItem[]>([]);
  const [routes, setRoutes] = useState<RoutePayload[]>([]);
  const [heatPoints, setHeatPoints] = useState<HeatPoint[]>([]);
  const [selectedActivityId, setSelectedActivityId] = useState<number | null>(null);
  const [hoveredActivityId, setHoveredActivityId] = useState<number | null>(null);
  const [visibleRouteIds, setVisibleRouteIds] = useState<Set<number> | null>(null);
  const [selectedActivity, setSelectedActivity] = useState<ActivityListItem | null>(null);
  const [isSettingsOpen, setIsSettingsOpen] = useState(false);
  const [isImporting, setIsImporting] = useState(false);
  const [isResetting, setIsResetting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadData = useCallback(async () => {
    const [nextSummary, nextActivities, nextRoutes, nextHeatPoints] = await Promise.all([
      getSummary(),
      getLatestActivities(10000),
      getRoutes(),
      getHeatPoints(18000),
    ]);
    setSummary(nextSummary);
    setActivities(nextActivities);
    setRoutes(nextRoutes);
    setHeatPoints(nextHeatPoints);
    setVisibleRouteIds(null);
    setView(nextSummary.hasData ? "ready" : "empty");
  }, []);

  useEffect(() => {
    async function boot() {
      try {
        const status = await getAppStatus();
        if (status.hasData) {
          await loadData();
        } else {
          setView("empty");
        }
      } catch (bootError) {
        setError(String(bootError));
        setView("error");
      }
    }
    void boot();
  }, [loadData]);

  const handleSelectArchive = useCallback(async () => {
    try {
      setError(null);
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [{ name: "Strava export", extensions: ["zip"] }],
      });

      if (typeof selected !== "string") return;

      setIsImporting(true);
      setView("importing");
      await waitForNextPaint();
      await sleep(1000);
      const result = await importStravaArchive(selected);
      setImportSummary(result);
      await loadData();
      setIsSettingsOpen(false);
    } catch (importError) {
      setError(String(importError));
      setView(summary?.hasData ? "ready" : "error");
    } finally {
      setIsImporting(false);
    }
  }, [loadData, summary?.hasData]);

  const handleReset = useCallback(async () => {
    const confirmed = window.confirm("Delete all imported Strava Heatmap data from this device?");
    if (!confirmed) return;
    try {
      setIsResetting(true);
      await waitForNextPaint();
      await sleep(1000);
      await resetData();
      setSummary(null);
      setImportSummary(null);
      setActivities([]);
      setRoutes([]);
      setHeatPoints([]);
      setSelectedActivityId(null);
      setHoveredActivityId(null);
      setVisibleRouteIds(null);
      setSelectedActivity(null);
      setIsSettingsOpen(false);
      setView("empty");
    } catch (resetError) {
      setError(String(resetError));
    } finally {
      setIsResetting(false);
    }
  }, []);

  const handleSelectActivity = useCallback(async (activity: ActivityListItem) => {
    setSelectedActivityId(activity.id);
    const detail = await getActivityDetail(activity.id);
    setSelectedActivity(detail ?? activity);
  }, []);

  const handleRouteSelect = useCallback(
    async (activityId: number) => {
      setSelectedActivityId(activityId);
      const detail = await getActivityDetail(activityId);
      setSelectedActivity(detail);
    },
    [],
  );

  const visibleActivities = useMemo(() => {
    if (!visibleRouteIds) return activities;
    return activities.filter((activity) => visibleRouteIds.has(activity.id));
  }, [activities, visibleRouteIds]);

  const handleVisibleRouteIdsChange = useCallback((activityIds: number[]) => {
    setVisibleRouteIds(new Set(activityIds));
  }, []);

  if (view === "loading") {
    return (
      <main className="loading-screen">
        <div className="loading-mark" />
        <span>Opening private atlas</span>
      </main>
    );
  }

  if (view === "empty" || view === "importing" || view === "error") {
    return (
      <ImportDropzone
        status={view === "importing" ? "importing" : error ? "error" : "empty"}
        error={error}
        summary={importSummary}
        onSelectArchive={handleSelectArchive}
      />
    );
  }

  return (
    <main className="app-shell">
      <Sidebar
        summary={summary}
        activities={visibleActivities}
        selectedActivityId={selectedActivityId}
        onOpenSettings={() => setIsSettingsOpen(true)}
        onSelectActivity={handleSelectActivity}
        onActivityHover={setHoveredActivityId}
      />
      <HeatmapMap
        routes={routes}
        heatPoints={heatPoints}
        selectedActivityId={selectedActivityId}
        hoveredActivityId={hoveredActivityId}
        onRouteSelect={handleRouteSelect}
        onVisibleRouteIdsChange={handleVisibleRouteIdsChange}
      />
      {error ? <div className="toast-error">{error}</div> : null}
      <ActivityModal activity={selectedActivity} onClose={() => setSelectedActivity(null)} />
      <SettingsModal
        isOpen={isSettingsOpen}
        summary={summary}
        importSummary={importSummary}
        isImporting={isImporting}
        isResetting={isResetting}
        onImport={handleSelectArchive}
        onReset={handleReset}
        onClose={() => setIsSettingsOpen(false)}
      />
    </main>
  );
}

export default App;
