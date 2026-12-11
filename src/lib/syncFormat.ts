/** Formatting helpers shared by the sync view and its tests. */

export interface ChannelSpeed {
  channel: string;
  mbps: number;
}

export function formatMbps(mbps: number): string {
  if (!Number.isFinite(mbps) || mbps <= 0) return "0 MB/s";
  return `${mbps.toFixed(1)} MB/s`;
}

/**
 * Render the per-channel historical throughput recorded by we-sync's
 * auto-selection. Unknown channels keep their original label so a future
 * transport (e.g. multipath) still shows up without a code change.
 */
export function formatChannelSpeeds(stats: ChannelSpeed[]): string {
  return stats
    .filter((stat) => Number.isFinite(stat.mbps) && stat.mbps > 0)
    .map((stat) => `${stat.channel.toUpperCase()} ${formatMbps(stat.mbps)}`)
    .join(" · ");
}
