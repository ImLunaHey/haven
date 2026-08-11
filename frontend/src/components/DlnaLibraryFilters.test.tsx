import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import DlnaLibraryFilters from "./DlnaLibraryFilters";

describe("DlnaLibraryFilters", () => {
  afterEach(cleanup);

  it("submits search and changes server-side sort", async () => {
    const onQueryChange = vi.fn();
    const onSortChange = vi.fn();
    render(<DlnaLibraryFilters canSearch canSort onQueryChange={onQueryChange} onSortChange={onSortChange} query="" sort="default" />);
    await userEvent.type(screen.getByRole("textbox", { name: "Search network library" }), "Midnight");
    await userEvent.click(screen.getByRole("button", { name: "Search" }));
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Sort network library" }), "title_descending");
    expect(onQueryChange).toHaveBeenCalledWith("Midnight");
    expect(onSortChange).toHaveBeenCalledWith("title_descending");
  });

  it("quietly disables features a server does not advertise", () => {
    render(<DlnaLibraryFilters canSearch={false} canSort={false} onQueryChange={vi.fn()} onSortChange={vi.fn()} query="" sort="default" />);
    expect(screen.getByRole("textbox", { name: "Search network library" })).toBeDisabled();
    expect(screen.getByRole("combobox", { name: "Sort network library" })).toBeDisabled();
  });
});
