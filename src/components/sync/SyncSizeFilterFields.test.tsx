import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";

import SyncSizeFilterFields from "./SyncSizeFilterFields";
import { DEFAULT_SYNC_FILTER } from "@/lib/syncConfig";

describe("SyncSizeFilterFields", () => {
  it("commits a decimal minimum on blur", async () => {
    const onChange = vi.fn();
    render(
      <SyncSizeFilterFields value={DEFAULT_SYNC_FILTER} onChange={onChange} />,
    );

    const min = screen.getByLabelText(/minimum size/i);
    await userEvent.clear(min);
    await userEvent.type(min, "2.5");
    await userEvent.tab();

    await waitFor(() =>
      expect(onChange).toHaveBeenCalledWith({ min_mb: 2.5, max_mb: 0 }),
    );
  });

  it("treats an empty field as zero (unlimited)", async () => {
    const onChange = vi.fn();
    render(
      <SyncSizeFilterFields value={DEFAULT_SYNC_FILTER} onChange={onChange} />,
    );

    const min = screen.getByLabelText(/minimum size/i);
    await userEvent.clear(min);
    await userEvent.tab();

    await waitFor(() =>
      expect(onChange).toHaveBeenCalledWith({ min_mb: 0, max_mb: 0 }),
    );
  });

  it("shows an error and does not commit when min > max", async () => {
    const onChange = vi.fn();
    render(
      <SyncSizeFilterFields value={{ min_mb: 50, max_mb: 0 }} onChange={onChange} />,
    );

    const max = screen.getByLabelText(/maximum size/i);
    await userEvent.clear(max);
    await userEvent.type(max, "20");
    await userEvent.tab();

    expect(await screen.findByRole("alert")).toHaveTextContent(
      /minimum size cannot be greater/i,
    );
    expect(onChange).not.toHaveBeenCalled();
  });

  it("rejects a negative value without committing", async () => {
    const onChange = vi.fn();
    render(
      <SyncSizeFilterFields value={DEFAULT_SYNC_FILTER} onChange={onChange} />,
    );

    const min = screen.getByLabelText(/minimum size/i);
    fireEvent.change(min, { target: { value: "-1" } });
    fireEvent.blur(min);

    expect(await screen.findByRole("alert")).toHaveTextContent(
      /cannot be negative/i,
    );
    expect(onChange).not.toHaveBeenCalled();
  });
});
