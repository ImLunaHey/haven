import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "../App";

const renderRoute = (route: string) =>
  render(
    <MemoryRouter initialEntries={[route]}>
      <App />
    </MemoryRouter>,
  );

describe("documentation routes", () => {
  afterEach(() => {
    window.localStorage.clear();
    delete document.documentElement.dataset.theme;
  });

  it("renders the overview and navigates to getting started", async () => {
    renderRoute("/");
    expect(screen.getByRole("heading", { name: /The home is the product/ })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("link", { name: "Get started" }));
    expect(screen.getByRole("heading", { name: "A real stack in three small processes." })).toBeInTheDocument();
  });

  it("renders the architecture event path", () => {
    renderRoute("/architecture");
    expect(screen.getByRole("heading", { name: "Every state change tells the same story." })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "State engine" })).toBeInTheDocument();
  });

  it("keeps navigation available on missing documents", () => {
    renderRoute("/missing-document");
    expect(screen.getByRole("heading", { name: "That document is not here." })).toBeInTheDocument();
    expect(screen.getAllByRole("link", { name: "Overview" })).toHaveLength(2);
  });

  it("applies the appearance toggle through the shared layout", async () => {
    renderRoute("/");
    const toggle = screen.getByRole("button", { name: /Switch to (light|dark) appearance/ });
    const initial = document.documentElement.dataset.theme;
    await userEvent.click(toggle);
    expect(document.documentElement.dataset.theme).not.toBe(initial);
  });
});
