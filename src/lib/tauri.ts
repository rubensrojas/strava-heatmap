import { invoke } from "@tauri-apps/api/core";
import type {
  ActivityListItem,
  AppStatus,
  HeatPoint,
  ImportSummary,
  RoutePayload,
  SummaryStats,
} from "../types";

export function getAppStatus() {
  return invoke<AppStatus>("get_app_status");
}

export function importStravaArchive(path: string) {
  return invoke<ImportSummary>("import_strava_archive", { path });
}

export function resetData() {
  return invoke<void>("reset_data");
}

export function getSummary() {
  return invoke<SummaryStats>("get_summary");
}

export function getLatestActivities(limit = 80) {
  return invoke<ActivityListItem[]>("get_latest_activities", { limit });
}

export function getRoutes() {
  return invoke<RoutePayload[]>("get_routes");
}

export function getActivityDetail(activityId: number) {
  return invoke<ActivityListItem | null>("get_activity_detail", { activityId });
}

export function getHeatPoints(maxPoints = 18000) {
  return invoke<HeatPoint[]>("get_heat_points", { maxPoints });
}
