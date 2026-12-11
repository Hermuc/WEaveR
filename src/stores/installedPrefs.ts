import { create } from "zustand";

import { CONFIG_KEYS } from "@/lib/config-keys";
import { inTauri, invoke, tryInvoke } from "@/lib/tauri";

/**
 * Safe default: Wallpaper Engine's bundled samples are hidden until the user
 * explicitly asks to see them. A missing config key (older settings.json) or
 * a failed probe must keep this value, never fall through to "visible".
 */
export const DEFAULT_SHOW_BUILTIN_WALLPAPERS = false;

interface InstalledPrefsState {
  showBuiltinWallpapers: boolean;
  /** Guards the one-shot config probe; hydration never blocks the view. */
  hydrated: boolean;
  hydrate: () => Promise<void>;
  setShowBuiltinWallpapers: (next: boolean) => void;
}

/**
 * Shared by the toolbar switch and the filter hook. Keeping this in one
 * zustand store (instead of one useState per caller) is what makes the list
 * update the instant the switch flips.
 */
export const useInstalledPrefsStore = create<InstalledPrefsState>((set, get) => ({
  showBuiltinWallpapers: DEFAULT_SHOW_BUILTIN_WALLPAPERS,
  hydrated: false,
  hydrate: async () => {
    if (get().hydrated) return;
    set({ hydrated: true });
    if (!inTauri) return;
    const value = await tryInvoke<boolean>(
      "config_get",
      { path: CONFIG_KEYS.SHOW_BUILTIN_WALLPAPERS },
      DEFAULT_SHOW_BUILTIN_WALLPAPERS,
    );
    if (typeof value === "boolean") {
      set({ showBuiltinWallpapers: value });
    }
  },
  setShowBuiltinWallpapers: (next) => {
    set({ showBuiltinWallpapers: next });
    if (!inTauri) return;
    void invoke("config_set", {
      path: CONFIG_KEYS.SHOW_BUILTIN_WALLPAPERS,
      value: next,
    }).catch((error) => {
      console.warn("persist show-builtin preference failed", error);
      // Roll back only if the user has not flipped it again meanwhile.
      set((state) =>
        state.showBuiltinWallpapers === next
          ? { showBuiltinWallpapers: !next }
          : state,
      );
    });
  },
}));
