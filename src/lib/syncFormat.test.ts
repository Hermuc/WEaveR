import { describe, expect, it } from "vitest";

import { formatChannelSpeeds, formatMbps } from "./syncFormat";

describe("formatMbps", () => {
  it("formats a positive speed with one decimal", () => {
    expect(formatMbps(35.24)).toBe("35.2 MB/s");
  });

  it("never shows a negative or invalid speed", () => {
    expect(formatMbps(0)).toBe("0 MB/s");
    expect(formatMbps(-5)).toBe("0 MB/s");
    expect(formatMbps(Number.NaN)).toBe("0 MB/s");
  });
});

describe("formatChannelSpeeds", () => {
  it("joins known channels in a stable order", () => {
    expect(
      formatChannelSpeeds([
        { channel: "mtp", mbps: 35.2 },
        { channel: "adb", mbps: 31.4 },
      ]),
    ).toBe("MTP 35.2 MB/s · ADB 31.4 MB/s");
  });

  it("drops channels without samples", () => {
    expect(
      formatChannelSpeeds([
        { channel: "mtp", mbps: 0 },
        { channel: "adb", mbps: 20 },
      ]),
    ).toBe("ADB 20.0 MB/s");
  });
});
