/**
 * Typed mirror of the parts of we-sync's AppConfig that WEaveR edits.
 *
 * we-sync owns the schema; this module only provides safe defaults and
 * normalisation so the UI never writes a value the engine cannot parse.
 * Field names stay snake_case because they are serialized straight into
 * settings.json's "sync" object and read by we-sync.
 */

export interface SyncGeneral {
  sync_on_start: boolean;
  close_to_tray: boolean;
  device_poll_secs: number;
  settle_delay_secs: number;
  max_retries: number;
}

export interface SyncSource {
  workshop_dir: string;
  mp4_only: boolean;
}

/** we-sync's Filter: min/max in MB, 0 means "no bound". */
export interface SyncSizeFilter {
  min_mb: number;
  max_mb: number;
}

export interface SyncTarget {
  remote_dir: string;
  name_template: string;
  skip_existing: boolean;
}

export interface SyncMultipath {
  port: number;
  chunk_kb: number;
  agent_path: string;
  allow_single_link: boolean;
  /** Unknown upstream fields are preserved when the config round-trips. */
  [key: string]: unknown;
}

export interface SyncTransport {
  prefer: string;
  adb_path: string;
  mtp_storage_index: number;
  multipath: SyncMultipath;
}

export interface SyncConfig {
  general: SyncGeneral;
  source: SyncSource;
  filter: SyncSizeFilter;
  target: SyncTarget;
  transport: SyncTransport;
}

/**
 * Matches we-sync's Filter::default(): min 5 MB, max unlimited. Keeping the
 * same default here is important — a fresh WEaveR install must not silently
 * sync every tiny preview file that the standalone we-sync tool would skip.
 */
export const DEFAULT_SYNC_FILTER: SyncSizeFilter = {
  min_mb: 5,
  max_mb: 0,
};

export const DEFAULT_SYNC_CONFIG: SyncConfig = {
  general: {
    sync_on_start: true,
    close_to_tray: true,
    device_poll_secs: 5,
    settle_delay_secs: 8,
    max_retries: 2,
  },
  source: { workshop_dir: "", mp4_only: true },
  filter: DEFAULT_SYNC_FILTER,
  target: {
    remote_dir: "/sdcard/.WE",
    name_template: "{title} [{id}].{ext}",
    skip_existing: true,
  },
  transport: {
    prefer: "auto",
    adb_path: "",
    mtp_storage_index: 0,
    multipath: { port: 5740, chunk_kb: 1024, agent_path: "", allow_single_link: false },
  },
};

export type SyncFilterError =
  | "invalid_number"
  | "negative"
  | "min_greater_than_max";

export type SyncMultipathError = "invalid_port" | "invalid_chunk";

function asRecord(value: unknown): Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : {};
}

function asBool(value: unknown, fallback: boolean): boolean {
  return typeof value === "boolean" ? value : fallback;
}

function asString(value: unknown, fallback: string): string {
  return typeof value === "string" ? value : fallback;
}

function asNonNegative(value: unknown, fallback: number): number {
  if (value === undefined || value === null || value === "") return fallback;
  const number = typeof value === "number" ? value : Number(value);
  if (!Number.isFinite(number)) return fallback;
  return number < 0 ? 0 : number;
}

function asNonNegativeInt(value: unknown, fallback: number): number {
  const number = asNonNegative(value, fallback);
  return Math.floor(number);
}

function asPort(value: unknown, fallback: number): number {
  const number = asNonNegativeInt(value, fallback);
  if (number < 1 || number > 65535) return fallback;
  return number;
}

function asPositiveInt(value: unknown, fallback: number): number {
  const number = asNonNegativeInt(value, fallback);
  return number > 0 ? number : fallback;
}

/**
 * Normalise a filter coming from settings.json or the backend.
 *
 * - missing/invalid -> we-sync defaults (5 MB min, unlimited max)
 * - negative -> 0 (no bound), never a negative byte count
 * - fractional values are preserved: we-sync stores f64 MB
 */
export function normalizeSyncFilter(raw: unknown): SyncSizeFilter {
  const value = asRecord(raw);
  return {
    min_mb: asNonNegative(value.min_mb, DEFAULT_SYNC_FILTER.min_mb),
    max_mb: asNonNegative(value.max_mb, DEFAULT_SYNC_FILTER.max_mb),
  };
}

/** Deep-normalise the whole config while preserving unknown future fields. */
export function normalizeSyncConfig(raw: unknown): SyncConfig {
  const src = asRecord(raw);
  const general = asRecord(src.general);
  const source = asRecord(src.source);
  const target = asRecord(src.target);
  const transport = asRecord(src.transport);
  const multipathRaw = asRecord(transport.multipath);
  const multipath: SyncMultipath = {
    ...DEFAULT_SYNC_CONFIG.transport.multipath,
    ...multipathRaw,
    port: asPort(multipathRaw.port, DEFAULT_SYNC_CONFIG.transport.multipath.port),
    chunk_kb: asPositiveInt(
      multipathRaw.chunk_kb,
      DEFAULT_SYNC_CONFIG.transport.multipath.chunk_kb,
    ),
    agent_path: asString(
      multipathRaw.agent_path,
      DEFAULT_SYNC_CONFIG.transport.multipath.agent_path,
    ),
    allow_single_link: asBool(
      multipathRaw.allow_single_link,
      DEFAULT_SYNC_CONFIG.transport.multipath.allow_single_link,
    ),
  };

  return {
    general: {
      ...DEFAULT_SYNC_CONFIG.general,
      sync_on_start: asBool(general.sync_on_start, DEFAULT_SYNC_CONFIG.general.sync_on_start),
      close_to_tray: asBool(general.close_to_tray, DEFAULT_SYNC_CONFIG.general.close_to_tray),
      device_poll_secs: Math.max(
        1,
        asNonNegativeInt(general.device_poll_secs, DEFAULT_SYNC_CONFIG.general.device_poll_secs),
      ),
      settle_delay_secs: asNonNegativeInt(
        general.settle_delay_secs,
        DEFAULT_SYNC_CONFIG.general.settle_delay_secs,
      ),
      max_retries: asNonNegativeInt(
        general.max_retries,
        DEFAULT_SYNC_CONFIG.general.max_retries,
      ),
    },
    source: {
      ...DEFAULT_SYNC_CONFIG.source,
      workshop_dir: asString(source.workshop_dir, DEFAULT_SYNC_CONFIG.source.workshop_dir),
      mp4_only: asBool(source.mp4_only, DEFAULT_SYNC_CONFIG.source.mp4_only),
    },
    filter: normalizeSyncFilter(src.filter),
    target: {
      ...DEFAULT_SYNC_CONFIG.target,
      remote_dir: asString(target.remote_dir, DEFAULT_SYNC_CONFIG.target.remote_dir),
      name_template: asString(target.name_template, DEFAULT_SYNC_CONFIG.target.name_template),
      skip_existing: asBool(target.skip_existing, DEFAULT_SYNC_CONFIG.target.skip_existing),
    },
    transport: {
      ...DEFAULT_SYNC_CONFIG.transport,
      prefer: asString(transport.prefer, DEFAULT_SYNC_CONFIG.transport.prefer),
      adb_path: asString(transport.adb_path, DEFAULT_SYNC_CONFIG.transport.adb_path),
      mtp_storage_index: asNonNegativeInt(
        transport.mtp_storage_index,
        DEFAULT_SYNC_CONFIG.transport.mtp_storage_index,
      ),
      multipath,
    },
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

/** Validate the multipath parameters before persistence. */
export function validateSyncMultipath(
  multipath: Pick<SyncMultipath, "port" | "chunk_kb">,
): SyncMultipathError | null {
  if (
    !Number.isInteger(multipath.port) ||
    multipath.port < 1 ||
    multipath.port > 65535
  ) {
    return "invalid_port";
  }
  if (
    !Number.isInteger(multipath.chunk_kb) ||
    multipath.chunk_kb <= 0
  ) {
    return "invalid_chunk";
  }
  return null;
}

/**
 * Parse one MB input field. Empty means 0 ("not limited"), matching the
 * placeholder semantics of we-sync's config file. Returns null for text that
 * is not a finite number.
 */
export function parseMbInput(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === "") return 0;
  const value = Number(trimmed);
  return Number.isFinite(value) ? value : null;
}
