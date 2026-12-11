import { describe, expect, it } from "vitest";

import { formatMbps } from "./syncFormat";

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
