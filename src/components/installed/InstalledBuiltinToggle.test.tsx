import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";

import InstalledBuiltinToggle from "./InstalledBuiltinToggle";
import { CONFIG_KEYS } from "@/lib/config-keys";
import { registerCommandMock, setupTauriMocks } from "@/lib/tauri-mock";
import {
  DEFAULT_SHOW_BUILTIN_WALLPAPERS,
  useInstalledPrefsStore,
} from "@/stores/installedPrefs";

describe("InstalledBuiltinToggle", () => {
  beforeEach(() => {
    setupTauriMocks();
    // The store is module-level: reset it so hydration runs in every test.
    useInstalledPrefsStore.setState({
      showBuiltinWallpapers: DEFAULT_SHOW_BUILTIN_WALLPAPERS,
      hydrated: false,
    });
  });

  it("reflects the stored preference", async () => {
    registerCommandMock("config_get", (args: { path: string }) =>
      args.path === CONFIG_KEYS.SHOW_BUILTIN_WALLPAPERS ? true : false,
    );

    render(<InstalledBuiltinToggle />);

    await waitFor(() => {
      expect(screen.getByRole("switch")).toHaveAttribute(
        "aria-checked",
        "true",
      );
    });
  });

  it("defaults to hidden when the key is missing", async () => {
    registerCommandMock("config_get", () => null);

    render(<InstalledBuiltinToggle />);

    await waitFor(() => {
      expect(screen.getByRole("switch")).toHaveAttribute(
        "aria-checked",
        "false",
      );
    });
  });

  it("persists the new value when toggled", async () => {
    let written: unknown = null;
    registerCommandMock("config_get", () => false);
    registerCommandMock("config_set", (args: unknown) => {
      written = args;
    });

    render(<InstalledBuiltinToggle />);
    const toggle = screen.getByRole("switch");

    await userEvent.click(toggle);

    await waitFor(() => {
      expect(toggle).toHaveAttribute("aria-checked", "true");
      expect(written).toEqual({
        path: CONFIG_KEYS.SHOW_BUILTIN_WALLPAPERS,
        value: true,
      });
    });
  });
});
