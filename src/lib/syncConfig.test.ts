import { describe, expect, it } from "vitest";

import {
  DEFAULT_SYNC_CONFIG,
  normalizeSyncConfig,
  parseMbInput,
  validateSyncFilter,
} from "./syncConfig";

describe("sync config defaults", () => {
  it("uses the recommended defaults", () => {
    const config = normalizeSyncConfig(undefined);
    expect(config.auto_start).toBe(true);
    expect(config.min_mb).toBe(5);
    expect(config.max_mb).toBe(0);
    expect(config.remote_dir).toBe("/sdcard/.WEFT");
    expect(config.poll_secs).toBe(3);
    expect(DEFAULT_SYNC_CONFIG.auto_start).toBe(true);
  });

  it("maps the previous nested engine shape", () => {
    const config = normalizeSyncConfig({
      general: { sync_on_start: false },
      filter: { min_mb: 12.5, max_mb: 300 },
      target: { remote_dir: "/sdcard/.WE" },
      transport: { adb_path: "C:/platform-tools/adb.exe" },
    });
    expect(config.auto_start).toBe(false);
    expect(config.min_mb).toBe(12.5);
    expect(config.max_mb).toBe(300);
    expect(config.remote_dir).toBe("/sdcard/.WE");
    expect(config.adb_path).toBe("C:/platform-tools/adb.exe");
  });

  it("prefers the flat shape and clamps invalid numbers", () => {
    const config = normalizeSyncConfig({
      auto_start: true,
      min_mb: -10,
      max_mb: "abc",
      poll_secs: 0,
    });
    expect(config.min_mb).toBe(0);
    expect(config.max_mb).toBe(0);
    expect(config.poll_secs).toBe(1);
  });
});

describe("validateSyncFilter", () => {
  it("accepts zero bounds and a valid bounded range", () => {
    expect(validateSyncFilter({ min_mb: 0, max_mb: 0 })).toBeNull();
    expect(validateSyncFilter({ min_mb: 5, max_mb: 100 })).toBeNull();
  });

  it("rejects negative values", () => {
    expect(validateSyncFilter({ min_mb: -1, max_mb: 0 })).toBe("negative");
  });

  it("rejects min > max only when max is bounded", () => {
    expect(validateSyncFilter({ min_mb: 100, max_mb: 50 })).toBe(
      "min_greater_than_max",
    );
    expect(validateSyncFilter({ min_mb: 100, max_mb: 0 })).toBeNull();
  });

  it("rejects non-finite numbers", () => {
    expect(validateSyncFilter({ min_mb: Number.NaN, max_mb: 0 })).toBe(
      "invalid_number",
    );
  });
});

describe("parseMbInput", () => {
  it("treats empty input as zero (unlimited)", () => {
    expect(parseMbInput("  ")).toBe(0);
  });

  it("parses decimals", () => {
    expect(parseMbInput("2.5")).toBe(2.5);
  });

  it("rejects non-numeric text", () => {
    expect(parseMbInput("abc")).toBeNull();
  });
});
