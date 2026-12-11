import { PackageOpen } from "lucide-react";

import { Switch } from "@/components/common/Switch";
import { Tooltip } from "@/components/common/Tooltip";
import { useTranslation } from "@/i18n/hooks";
import { useShowBuiltinWallpapers } from "@/hooks/installed/useShowBuiltinWallpapers";
import { inTauri } from "@/lib/tauri";
import { cn } from "@/lib/utils";

const SWITCH_ID = "installed-show-builtin-wallpapers";

/**
 * Toolbar switch for Wallpaper Engine's bundled sample projects.
 *
 * Purely a display filter: the folders under projects/defaultprojects belong
 * to Steam and are restored on update, so the switch never deletes anything.
 */
export default function InstalledBuiltinToggle() {
  const { t } = useTranslation();
  const { showBuiltinWallpapers, setShowBuiltinWallpapers } =
    useShowBuiltinWallpapers();

  return (
    <Tooltip content={t("settings.show_builtin_wallpapers_hint")} side="bottom">
      <label
        htmlFor={SWITCH_ID}
        className={cn(
          "group flex h-9.5 shrink-0 cursor-pointer items-center gap-2 rounded-md border px-2.5 transition-colors",
          showBuiltinWallpapers
            ? "border-primary/60 bg-primary/15 text-foreground"
            : "border-border bg-surface-sunken text-muted hover:border-border-strong hover:text-foreground",
        )}
      >
        <PackageOpen className="size-3.5 transition-colors" />
        <span className="text-[11px] font-medium whitespace-nowrap">
          {t("settings.show_builtin_wallpapers")}
        </span>
        <Switch
          id={SWITCH_ID}
          size="sm"
          checked={showBuiltinWallpapers}
          onCheckedChange={setShowBuiltinWallpapers}
          disabled={!inTauri}
        />
      </label>
    </Tooltip>
  );
}
