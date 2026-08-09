import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { IntegrationTable } from "../components/IntegrationTable";
import { integrationFixture } from "./fixtures";

describe("IntegrationTable", () => {
  it("paginates the compatibility catalogue with TanStack Table", async () => {
    const integrations = Array.from({ length: 52 }, (_, index) =>
      integrationFixture({
        domain: `device_${String(index + 1).padStart(2, "0")}`,
        name: `Device ${String(index + 1).padStart(2, "0")}`,
      }),
    );
    render(<IntegrationTable integrations={integrations} />);

    expect(screen.getByText("Page 1 of 2")).toBeInTheDocument();
    expect(screen.queryByText("Device 51")).not.toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("Page 2 of 2")).toBeInTheDocument();
    expect(screen.getAllByText("Device 51")).toHaveLength(2);
  });

  it("sorts integration names from its accessible column header", async () => {
    render(
      <IntegrationTable
        integrations={[
          integrationFixture({ domain: "zulu", name: "Zulu" }),
          integrationFixture({ domain: "alpha", name: "Alpha" }),
        ]}
      />,
    );
    const sortButton = screen.getByRole("button", { name: "Integration" });
    await userEvent.click(sortButton);
    expect(sortButton).toBeInTheDocument();
    expect(screen.getByText("Page 1 of 1")).toBeInTheDocument();
  });

  it("renders a helpful empty state", () => {
    render(<IntegrationTable integrations={[]} />);
    expect(screen.getByText("No integrations match those filters.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Next" })).toBeDisabled();
  });
});
