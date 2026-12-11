import { useCallback, useEffect, useState } from "react";

import { inTauri, tryInvoke, tryInvokeAction } from "@/lib/tauri";
import {
  DEFAULT_SYNC_CONFIG,
  normalizeSyncConfig,
  type SyncConfig,
} from "@/lib/syncConfig";

interface SaveResult {
  ok: boolean;
  error?: string;
}

/**
 * Loads the full we-sync config, exposes an immutable updater and persists it
 * through sync_config_set. The backend forwards the parsed AppConfig to the
 * running engine, so a save applies immediately without restarting sync.
 */
export function useSyncConfig() {
  const [config, setConfig] = useState<SyncConfig>(DEFAULT_SYNC_CONFIG);
  // Outside Tauri there is no config command to wait for; start settled so the
  // UI can render immediately in browser/dev/test contexts.
  const [loading, setLoading] = useState(inTauri);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!inTauri) return;
    let active = true;
    void tryInvoke<unknown>("sync_config_get").then((raw) => {
      if (!active) return;
      setConfig(normalizeSyncConfig(raw));
      setLoading(false);
    });
    return () => {
      active = false;
    };
  }, []);

  const update = useCallback((patch: (current: SyncConfig) => SyncConfig) => {
    setConfig((current) => patch(current));
  }, []);

  /**
   * Persist a config. Callers that intentionally hide advanced fields pass the
   * complete default-based config, so the hidden fields cannot keep stale
   * values from an older installation.
   */
  const save = useCallback(
    async (next?: SyncConfig): Promise<SaveResult> => {
      if (!inTauri) return { ok: true };
      setSaving(true);
      const result = await tryInvokeAction("sync_config_set", {
        config: next ?? config,
      });
      setSaving(false);
      return result.ok ? { ok: true } : { ok: false, error: result.error };
    },
    [config],
  );

  return { config, loading, saving, update, save };
}
