import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { integrationCatalogue } from "../data/catalogue";
import { CompatibilityPage } from "../pages/CompatibilityPage";

const total = integrationCatalogue.length.toLocaleString("en-GB");
const supported = integrationCatalogue
  .filter((integration) => integration.level === "supported")
  .length.toLocaleString("en-GB");

describe("CompatibilityPage", () => {
  it("searches the complete integration catalogue", async () => {
    render(<CompatibilityPage />);
    expect(screen.getByText(`Showing ${total} of ${total} integrations`)).toBeInTheDocument();
    await userEvent.type(screen.getByRole("searchbox", { name: "Search integrations" }), "Z-Wave");
    expect(screen.getAllByText("Z-Wave").length).toBeGreaterThan(0);
    expect(screen.getByText(new RegExp(`Showing \\d+ of ${total} integrations`))).toBeInTheDocument();
  });

  it("filters explicit supported claims", async () => {
    render(<CompatibilityPage />);
    await userEvent.click(screen.getByRole("button", { name: "Supported" }));
    expect(screen.getByText(`Showing ${supported} of ${total} integrations`)).toBeInTheDocument();
    await userEvent.type(
      screen.getByRole("searchbox", { name: "Search integrations" }),
      "Backup",
    );
    expect(screen.getAllByText("Backup").length).toBeGreaterThan(0);
  });
});
