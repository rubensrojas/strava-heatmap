export type AppStatus = {
  hasData: boolean;
};

export type ImportSummary = {
  sourceName: string;
  activitiesImported: number;
  activitiesSkipped: number;
  activitiesFailed: number;
  unsupportedFiles: number;
  duplicateActivities: number;
  pointsImported: number;
  startedAt: string;
  finishedAt: string;
};

export type SummaryStats = {
  hasData: boolean;
  totalActivities: number;
  totalDistanceM: number;
  totalMovingTimeS: number;
  totalElevationGainM: number;
  totalPoints: number;
  earliestActivity: string | null;
  latestActivity: string | null;
  lastImport: ImportSummary | null;
};

export type ActivityListItem = {
  id: number;
  stravaId: string;
  name: string;
  sportType: string;
  startTime: string | null;
  distanceM: number | null;
  movingTimeS: number | null;
  elapsedTimeS: number | null;
  elevationGainM: number | null;
  averageHeartRate: number | null;
  maxHeartRate: number | null;
  sourceFilename: string;
  minLat: number;
  minLon: number;
  maxLat: number;
  maxLon: number;
  pointCount: number;
};

export type RoutePayload = {
  id: number;
  stravaId: string;
  name: string;
  sportType: string;
  startTime: string | null;
  distanceM: number | null;
  movingTimeS: number | null;
  elapsedTimeS: number | null;
  elevationGainM: number | null;
  averageHeartRate: number | null;
  maxHeartRate: number | null;
  minLat: number;
  minLon: number;
  maxLat: number;
  maxLon: number;
  coordinates: [number, number][];
};

export type HeatPoint = {
  lat: number;
  lon: number;
  weight: number;
};
