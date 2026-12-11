import { renderHook } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { useTranslation } from "./hooks";

describe("useTranslation", () => {
  it("keeps the t function identity stable across renders", () => {
    const { result, rerender } = renderHook(() => useTranslation());
    const first = result.current.t;

    rerender();

    // Effects list t in their dependencies. A fresh function on every render
    // makes those effects run forever when they also update shared state.
    expect(result.current.t).toBe(first);
  });
});
