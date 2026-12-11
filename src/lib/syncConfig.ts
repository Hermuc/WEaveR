/**
 * Sync configuration stored under settings.json "sync".
 *
 * The previous nested engine config is normalised once so older installs keep
 * their size filter, auto-start choice and target folder.
 */

export interface SyncSizeFilter {
  min_mb: number;
  max_mb: number;
}

export interface SyncConfig {
  auto_start: boolean;
  min_mb: number;
  max_mb: number;
  remote_dir: string;
  adb_path: string;
  poll_secs: number;
}

export const DEFAULT_SYNC_FILTER: SyncSizeFilter = {
  min_mb: 5,
  max_mb: 0,
};

export const DEFAULT_SYNC_CONFIG: SyncConfig = {
  auto_start: true,
  min_mb: DEFAULT_SYNC_FILTER.min_mb,
  max_mb: DEFAULT_SYNC_FILTER.max_mb,
  remote_dir: "/sdcard/.WEFT",
  adb_path: "",
  poll_secs: 3,
};

export type SyncFilterError =
  | "invalid_number"
  | "negative"
  | "min_greater_than_max";

function asRecord(value: unknown): Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : {};
}

function asNumber(value: unknown, fallback: number): number {
  if (value === undefined || value === null || value === "") return fallback;
  const number = typeof value === "number" ? value : Number(value);
  if (!Number.isFinite(number)) return fallback;
  return number < 0 ? 0 : number;
}

function asString(value: unknown, fallback: string): string {
  return typeof value === "string" && value.trim() ? value : fallback;
}

/** Normalise the flat config, falling back to the legacy nested shape. */
export function normalizeSyncConfig(raw: unknown): SyncConfig {
  const src = asRecord(raw);
  const legacyGeneral = asRecord(src.general);
  const legacyFilter = asRecord(src.filter);
  const legacyTarget = asRecord(src.target);
  const legacyTransport = asRecord(src.transport);
  const autoStart =
    typeof src.auto_start === "boolean"
      ? src.auto_start
      : typeof legacyGeneral.sync_on_start === "boolean"
        ? legacyGeneral.sync_on_start
        : DEFAULT_SYNC_CONFIG.auto_start;
  const min = asNumber(
    src.min_mb !== undefined ? src.min_mb : legacyFilter.min_mb,
    DEFAULT_SYNC_CONFIG.min_mb,
  );
  const max = asNumber(
    src.max_mb !== undefined ? src.max_mb : legacyFilter.max_mb,
    DEFAULT_SYNC_CONFIG.max_mb,
  );
  return {
    auto_start: autoStart,
    min_mb: min,
    max_mb: max,
    remote_dir: asString(
      src.remote_dir !== undefined ? src.remote_dir : legacyTarget.remote_dir,
      DEFAULT_SYNC_CONFIG.remote_dir,
    ),
    adb_path: asString(
      src.adb_path !== undefined ? src.adb_path : legacyTransport.adb_path,
      DEFAULT_SYNC_CONFIG.adb_path,
    ),
    poll_secs: Math.max(1, Math.floor(asNumber(src.poll_secs, DEFAULT_SYNC_CONFIG.poll_secs))),
  };
}

/** Validate the user-editable filter before it is persisted. */
export function validateSyncFilter(filter: SyncSizeFilter): SyncFilterError | null {
  if (!Number.isFinite(filter.min_mb) || !Number.isFinite(filter.max_mb)) {
    return "invalid_number";
  }
  if (filter.min_mb < 0 || filter.max_mb < 0) return "negative";
  if (filter.max_mb > 0 && filter.min_mb > filter.max_mb) {
    return "min_greater_than_max";
  }
  return null;
}

/** Empty input means zero ("not limited"). */
export function parseMbInput(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === "") return 0;
  const value = Number(trimmed);
  return Number.isFinite(value) ? value : null;
}
