import { describe, expect, it } from "vitest";

import { isVisibleSource } from "./installedVisibility";

describe("isVisibleSource", () => {
  it("hides bundled samples when the switch is off", () => {
    expect(isVisibleSource({ source: "defaultprojects" }, false)).toBe(false);
  });

  it("shows bundled samples when the switch is on", () => {
    expect(isVisibleSource({ source: "defaultprojects" }, true)).toBe(true);
  });

  it("never hides user-downloaded or workshop wallpapers", () => {
    for (const source of ["myprojects", "workshop"] as const) {
      expect(isVisibleSource({ source }, false)).toBe(true);
      expect(isVisibleSource({ source }, true)).toBe(true);
    }
  });
});
