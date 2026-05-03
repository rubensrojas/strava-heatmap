export function formatDistance(meters: number | null | undefined) {
  if (!meters) return "0 km";
  return `${(meters / 1000).toFixed(meters >= 100000 ? 0 : 1)} km`;
}

export function formatDuration(seconds: number | null | undefined) {
  if (!seconds) return "0m";
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.round((seconds % 3600) / 60);
  if (hours === 0) return `${minutes}m`;
  return `${hours}h ${minutes.toString().padStart(2, "0")}m`;
}

export function formatElevation(meters: number | null | undefined) {
  if (!meters) return "0 m";
  return `${Math.round(meters).toLocaleString()} m`;
}

export function formatPace(seconds: number | null | undefined, meters: number | null | undefined) {
  if (!seconds || !meters) return "Not imported";
  const secondsPerKm = seconds / (meters / 1000);
  if (!Number.isFinite(secondsPerKm) || secondsPerKm <= 0) return "Not imported";
  const totalSeconds = Math.round(secondsPerKm);
  const minutes = Math.floor(totalSeconds / 60);
  const remainingSeconds = totalSeconds % 60;
  return `${minutes}:${remainingSeconds.toString().padStart(2, "0")} / km`;
}

export function formatHeartRate(value: number | null | undefined) {
  if (!value) return "Not imported";
  return `${Math.round(value)} bpm`;
}

export function formatDate(value: string | null | undefined) {
  if (!value) return "Unknown date";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return new Intl.DateTimeFormat(undefined, {
    month: "short",
    day: "numeric",
    year: "numeric",
  }).format(date);
}

export function formatDateTime(value: string | null | undefined) {
  if (!value) return "Unknown date";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return new Intl.DateTimeFormat(undefined, {
    month: "short",
    day: "numeric",
    year: "numeric",
    hour: "numeric",
    minute: "2-digit",
  }).format(date);
}
