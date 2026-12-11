import { describe, expect, it } from "vitest";

import { migrateLegacyStorage } from "./legacy-storage";

function makeStorage(values: Record<string, string>): Storage {
  const map = new Map(Object.entries(values));
  return {
    get length() {
      return map.size;
    },
    clear: () => map.clear(),
    getItem: (key) => map.get(key) ?? null,
    key: (index) => Array.from(map.keys())[index] ?? null,
    removeItem: (key) => {
      map.delete(key);
    },
    setItem: (key, value) => {
      map.set(key, value);
    },
  } as Storage;
}

describe("migrateLegacyStorage", () => {
  it("copies old keys to their new names and removes the old ones", () => {
    const storage = makeStorage({
      "weave.ui": '{"state":{"language":"zh"}}',
      "weave.theme": "light",
    });

    migrateLegacyStorage(storage);

    expect(storage.getItem("weft.ui")).toBe('{"state":{"language":"zh"}}');
    expect(storage.getItem("weft.theme")).toBe("light");
    expect(storage.getItem("weave.ui")).toBeNull();
    expect(storage.getItem("weave.theme")).toBeNull();
  });

  it("keeps an existing new value and still removes the old key", () => {
    const storage = makeStorage({
      "weave.theme": "light",
      "weft.theme": "dark",
    });

    migrateLegacyStorage(storage);

    expect(storage.getItem("weft.theme")).toBe("dark");
    expect(storage.getItem("weave.theme")).toBeNull();
  });
});
