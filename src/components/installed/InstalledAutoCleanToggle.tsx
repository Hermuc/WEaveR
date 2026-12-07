import { BrushCleaning } from "lucide-react";

import { Switch } from "@/components/common/Switch";
import { Tooltip } from "@/components/common/Tooltip";
import { useTranslation } from "@/i18n/hooks";
import { useAutoCleanUnsubscribed } from "@/hooks/installed/useAutoCleanUnsubscribed";
import { inTauri } from "@/lib/tauri";
import { cn } from "@/lib/utils";

const SWITCH_ID = "installed-auto-clean-unsubscribed";

/**
 * Opt-in switch for the startup sweep implemented by
 * `services::installed_cleanup` on the Rust side.
 *
 * The preference is read from and written to the backend config (not the
 * zustand UI store) so the startup thread can read it independently of this
 * component or the webview.
 */
export default function InstalledAutoCleanToggle() {
  const { t } = useTranslation();
  const { enabled, setEnabled } = useAutoCleanUnsubscribed();

  return (
    <Tooltip content={t("settings.auto_clean_unsubscribed_hint")} side="bottom">
      <label
        htmlFor={SWITCH_ID}
        className={cn(
          // Matches the toolbar's 38px icon buttons: same radius, border and
          // surface, plus the primary tint used by the other active toggles.
          "group flex h-9.5 shrink-0 cursor-pointer items-center gap-2 rounded-md border px-2.5 transition-colors",
          enabled
            ? "border-primary/60 bg-primary/15 text-foreground"
            : "border-border bg-surface-sunken text-muted hover:border-border-strong hover:text-foreground",
        )}
      >
        <BrushCleaning className="size-3.5 transition-colors" />
        <span className="text-[11px] font-medium whitespace-nowrap">
          {t("settings.auto_clean_unsubscribed")}
        </span>
        <Switch
          id={SWITCH_ID}
          size="sm"
          checked={enabled}
          onCheckedChange={setEnabled}
          disabled={!inTauri}
        />
      </label>
    </Tooltip>
  );
}
