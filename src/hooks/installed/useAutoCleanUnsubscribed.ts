import { useCallback, useEffect, useState } from "react";

import { CONFIG_KEYS } from "@/lib/config-keys";
import { inTauri, invoke, tryInvoke } from "@/lib/tauri";

/**
 * Reads and persists the Installed page's "clean unsubscribed wallpapers on
 * startup" switch.
 *
 * The backend is the source of truth: the Rust startup sweep reads this value
 * from settings.json without involving the webview, so mirroring it in the
 * zustand UI store would only add a second copy that can drift. The hook is
 * intentionally the only place that knows the config key and its default.
 */
export function useAutoCleanUnsubscribed() {
  const [enabled, setEnabledState] = useState(false);

  useEffect(() => {
    if (!inTauri) return;
    void tryInvoke<boolean>(
      "config_get",
      { path: CONFIG_KEYS.AUTO_CLEAN_UNSUBSCRIBED },
      false,
    ).then((value) => {
      // A missing key (older settings.json) or a failed probe keeps the safe
      // default: the switch stays off and no wallpaper is ever deleted.
      if (typeof value === "boolean") setEnabledState(value);
    });
  }, []);

  const setEnabled = useCallback((next: boolean) => {
    setEnabledState(next);
    if (!inTauri) return;
    void invoke("config_set", {
      path: CONFIG_KEYS.AUTO_CLEAN_UNSUBSCRIBED,
      value: next,
    }).catch((error) => {
      console.warn("persist auto-clean preference failed", error);
      // Only roll back if the user has not moved the switch again while the
      // write was in flight.
      setEnabledState((current) => (current === next ? !next : current));
    });
  }, []);

  return { enabled, setEnabled };
}
