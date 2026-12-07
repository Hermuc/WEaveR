import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";

import InstalledAutoCleanToggle from "./InstalledAutoCleanToggle";
import { CONFIG_KEYS } from "@/lib/config-keys";
import { registerCommandMock, setupTauriMocks } from "@/lib/tauri-mock";

describe("InstalledAutoCleanToggle", () => {
  beforeEach(() => {
    setupTauriMocks();
  });

  it("reflects the stored preference", async () => {
    registerCommandMock("config_get", (args: { path: string }) =>
      args.path === CONFIG_KEYS.AUTO_CLEAN_UNSUBSCRIBED ? true : false,
    );

    render(<InstalledAutoCleanToggle />);

    await waitFor(() => {
      expect(screen.getByRole("switch")).toHaveAttribute(
        "aria-checked",
        "true",
      );
    });
  });

  it("defaults to off when the key is missing", async () => {
    registerCommandMock("config_get", () => null);

    render(<InstalledAutoCleanToggle />);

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

    render(<InstalledAutoCleanToggle />);
    const toggle = screen.getByRole("switch");

    await userEvent.click(toggle);

    await waitFor(() => {
      expect(toggle).toHaveAttribute("aria-checked", "true");
      expect(written).toEqual({
        path: CONFIG_KEYS.AUTO_CLEAN_UNSUBSCRIBED,
        value: true,
      });
    });
  });
});
