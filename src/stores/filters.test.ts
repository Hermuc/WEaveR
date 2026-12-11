import { beforeEach, describe, expect, it } from "vitest";

import { DEFAULT_FILTERS, useFiltersStore } from "./filters";

describe("filters store", () => {
  beforeEach(() => {
    useFiltersStore.setState({
      filters: DEFAULT_FILTERS,
      showAdvanced: false,
      showInstalledAdvanced: false,
    });
  });

  it("keeps the filters object when setPage receives the current page", () => {
    const before = useFiltersStore.getState().filters;

    useFiltersStore.getState().setPage(before.page);

    // Publishing a new object would notify every subscriber and can turn a
    // page-restoring effect into an endless render loop.
    expect(useFiltersStore.getState().filters).toBe(before);
  });

  it("publishes a new filters object when the page changes", () => {
    const before = useFiltersStore.getState().filters;

    useFiltersStore.getState().setPage(2);

    const after = useFiltersStore.getState().filters;
    expect(after).not.toBe(before);
    expect(after.page).toBe(2);
  });
});
