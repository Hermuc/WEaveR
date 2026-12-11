import { describe, expect, it } from "vitest";

import {
  DEFAULT_SYNC_FILTER,
  normalizeSyncConfig,
  normalizeSyncFilter,
  parseMbInput,
  validateSyncFilter,
  validateSyncMultipath,
} from "./syncConfig";

describe("sync size filter defaults", () => {
  it("matches we-sync defaults: 5 MB minimum, unlimited maximum", () => {
    expect(DEFAULT_SYNC_FILTER).toEqual({ min_mb: 5, max_mb: 0 });
    expect(normalizeSyncFilter(undefined)).toEqual({ min_mb: 5, max_mb: 0 });
    expect(normalizeSyncConfig({}).filter).toEqual({ min_mb: 5, max_mb: 0 });
  });

  it("keeps explicit zero and fractional values", () => {
    expect(normalizeSyncFilter({ min_mb: 0, max_mb: 12.5 })).toEqual({
      min_mb: 0,
      max_mb: 12.5,
    });
  });

  it("clamps negative values to zero instead of producing negative bytes", () => {
    expect(normalizeSyncFilter({ min_mb: -10, max_mb: -1 })).toEqual({
      min_mb: 0,
      max_mb: 0,
    });
  });

  it("falls back to defaults for non-numeric values", () => {
    expect(normalizeSyncFilter({ min_mb: "abc", max_mb: Number.NaN })).toEqual({
      min_mb: 5,
      max_mb: 0,
    });
  });

  it("preserves unknown future fields when normalising the full config", () => {
    const normalized = normalizeSyncConfig({
      transport: { multipath: { future_flag: true } },
    });
    expect(normalized.transport.multipath.future_flag).toBe(true);
  });
});

describe("multipath config", () => {
  it("provides we-sync defaults when the block is missing", () => {
    const normalized = normalizeSyncConfig({});
    expect(normalized.transport.multipath).toMatchObject({
      port: 5740,
      chunk_kb: 1024,
      agent_path: "",
      allow_single_link: false,
    });
  });

  it("keeps explicit values and unknown future fields", () => {
    const normalized = normalizeSyncConfig({
      transport: {
        multipath: {
          port: 6000,
          chunk_kb: 512,
          agent_path: "C:/agents/wsync-agent-aarch64",
          allow_single_link: true,
          future_flag: true,
        },
      },
    });
    expect(normalized.transport.multipath).toMatchObject({
      port: 6000,
      chunk_kb: 512,
      agent_path: "C:/agents/wsync-agent-aarch64",
      allow_single_link: true,
      future_flag: true,
    });
  });

  it("falls back to defaults for an invalid port or chunk size", () => {
    const normalized = normalizeSyncConfig({
      transport: { multipath: { port: 0, chunk_kb: -1 } },
    });
    expect(normalized.transport.multipath.port).toBe(5740);
    expect(normalized.transport.multipath.chunk_kb).toBe(1024);
  });
});

describe("validateSyncMultipath", () => {
  it("accepts the default range", () => {
    expect(validateSyncMultipath({ port: 5740, chunk_kb: 1024 })).toBeNull();
  });

  it("rejects an out-of-range port", () => {
    expect(validateSyncMultipath({ port: 0, chunk_kb: 1024 })).toBe("invalid_port");
    expect(validateSyncMultipath({ port: 65536, chunk_kb: 1024 })).toBe("invalid_port");
  });

  it("rejects a non-positive chunk size", () => {
    expect(validateSyncMultipath({ port: 5740, chunk_kb: 0 })).toBe("invalid_chunk");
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
    // max = 0 means unlimited, so a non-zero minimum is valid.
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
