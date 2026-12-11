/**
 * One-time migration for browser storage written under the previous name.
 *
 * The old keys are the only place this module retains that name. The store
 * modules still read/write the new keys, so this must run before any zustand
 * persist store is created (main.tsx imports it first).
 */
const LEGACY_STORAGE_KEYS: Record<string, string> = {
  "weft.ui": "weave.ui",
  "weft.hotkeys": "weave.hotkeys",
  "weft.theme": "weave.theme",
  "weft.dotnet.ready": "weave.dotnet.ready",
};

export function migrateLegacyStorage(storage: Storage = localStorage): void {
  for (const [currentKey, legacyKey] of Object.entries(LEGACY_STORAGE_KEYS)) {
    if (storage.getItem(currentKey) === null) {
      const value = storage.getItem(legacyKey);
      if (value !== null) storage.setItem(currentKey, value);
    }
    storage.removeItem(legacyKey);
  }
}

if (typeof localStorage !== "undefined") {
  migrateLegacyStorage();
}
