import { useEffect } from "react";

import { useInstalledPrefsStore } from "@/stores/installedPrefs";

/**
 * Reads, hydrates and persists the Installed page's "show bundled wallpapers"
 * preference. The zustand store is the single source of truth so the toolbar
 * switch and the filter stay in sync.
 */
export function useShowBuiltinWallpapers() {
  const showBuiltinWallpapers = useInstalledPrefsStore(
    (s) => s.showBuiltinWallpapers,
  );
  const setShowBuiltinWallpapers = useInstalledPrefsStore(
    (s) => s.setShowBuiltinWallpapers,
  );
  const hydrate = useInstalledPrefsStore((s) => s.hydrate);

  useEffect(() => {
    void hydrate();
  }, [hydrate]);

  return { showBuiltinWallpapers, setShowBuiltinWallpapers };
}
