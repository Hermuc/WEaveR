import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";

import CollectionsView from "@/components/views/CollectionsView";
import { registerCommandMock, setupTauriMocks } from "@/lib/tauri-mock";
import { DEFAULT_FILTERS, useFiltersStore } from "@/stores/filters";
import { useNavStore } from "@/stores/nav";
import { useSteamSessionStore } from "@/stores/steam-session";

function collection(id: string, title: string) {
  return {
    pubfileid: id,
    title,
    preview_url: "",
    author: "Author",
    author_url: "",
    description: "",
    file_size: "",
    posted_date: "",
    updated_date: "",
    tags: [],
    rating_star_file: "",
    num_ratings: "",
    is_collection: true,
  };
}

describe("Collections view", () => {
  beforeEach(() => {
    setupTauriMocks();
    useFiltersStore.setState({
      filters: DEFAULT_FILTERS,
      showAdvanced: false,
    });
    useNavStore.setState({ sub: { kind: "none" }, stack: [] });
    useSteamSessionStore.setState({ phase: "signed-out" });
    registerCommandMock("workshop_browse_collections", () => ({
      items: [collection("9000001", "Test Collection")],
      total_items: 1,
      total_pages: 1,
      current_page: 1,
    }));
  });

  it("renders the collections list without a render loop", async () => {
    render(<CollectionsView />);

    // If the page-restoring effect re-publishes filters on every render this
    // assertion times out because the renderer never yields.
    expect(await screen.findByText("Test Collection")).toBeInTheDocument();
  }, 8000);
});
