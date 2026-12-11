/** Formatting helpers shared by the sync view and its tests. */

export function formatMbps(mbps: number): string {
  if (!Number.isFinite(mbps) || mbps <= 0) return "0 MB/s";
  return `${mbps.toFixed(1)} MB/s`;
}
