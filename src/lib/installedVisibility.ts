import type { InstalledWallpaper } from "@/types/workshop";

/**
 * Whether an installed item should be rendered in the current view.
 *
 * Wallpaper Engine's bundled sample projects live in
 * projects/defaultprojects. That directory belongs to Steam depot 431961 and
 * is restored on every update or file validation, so "deleting" them from
 * WEaveR only lasts until Steam notices the missing files. Hiding them is a
 * presentation decision: the switch controls this predicate and never touches
 * the disk.
 */
export function isVisibleSource(
  item: Pick<InstalledWallpaper, "source">,
  showBuiltinWallpapers: boolean,
): boolean {
  return showBuiltinWallpapers || item.source !== "defaultprojects";
}
