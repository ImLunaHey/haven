import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { CompatibilityPage } from "../pages/CompatibilityPage";

describe("CompatibilityPage", () => {
  it("searches the complete integration catalogue", async () => {
    render(<CompatibilityPage />);
    expect(screen.getByText("Showing 1,215 of 1,215 integrations")).toBeInTheDocument();
    await userEvent.type(screen.getByRole("searchbox", { name: "Search integrations" }), "Z-Wave");
    expect(screen.getAllByText("Z-Wave").length).toBeGreaterThan(0);
    expect(screen.getByText(/Showing \d+ of 1,215 integrations/)).toBeInTheDocument();
  });

  it("filters explicit supported claims", async () => {
    render(<CompatibilityPage />);
    await userEvent.click(screen.getByRole("button", { name: "Supported" }));
    expect(screen.getByText("Showing 9 of 1,215 integrations")).toBeInTheDocument();
    expect(screen.getAllByText("Backup").length).toBeGreaterThan(0);
  });
});
