import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";
import { BrandMark } from "../components/BrandMark";
import { CodeBlock } from "../components/CodeBlock";
import { CompatibilityFilters } from "../components/CompatibilityFilters";
import { DocLinkCard } from "../components/DocLinkCard";
import { DocsHeader } from "../components/DocsHeader";
import { DocsSidebar } from "../components/DocsSidebar";
import { IntegrationCard } from "../components/IntegrationCard";
import { MobileNav } from "../components/MobileNav";
import { PageHeader } from "../components/PageHeader";
import { SupportBadge } from "../components/SupportBadge";
import { SupportSummary } from "../components/SupportSummary";
import { ThemeToggle } from "../components/ThemeToggle";
import { integrationFixture } from "./fixtures";

describe("documentation presentation components", () => {
  it("renders the brand link", () => {
    render(<BrandMark />, { wrapper: MemoryRouter });
    expect(screen.getByRole("link", { name: /HavenDocumentation/i })).toHaveAttribute("href", "/");
  });

  it("toggles appearance from the header control", async () => {
    const onToggle = vi.fn();
    render(<ThemeToggle onToggle={onToggle} theme="dark" />);
    await userEvent.click(screen.getByRole("button", { name: "Switch to light appearance" }));
    expect(onToggle).toHaveBeenCalledOnce();
  });

  it("renders the desktop sidebar and mobile tabs", () => {
    render(
      <MemoryRouter initialEntries={["/compatibility"]}>
        <DocsSidebar />
        <MobileNav />
      </MemoryRouter>,
    );
    expect(screen.getAllByRole("link", { name: "Compatibility" })).toHaveLength(1);
    expect(screen.getByRole("link", { name: "Support" })).toHaveAttribute("aria-current", "page");
  });

  it("renders the docs header", () => {
    render(<DocsHeader onToggleTheme={vi.fn()} theme="light" />, { wrapper: MemoryRouter });
    expect(screen.getByText("A calmer operating system for the home.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Switch to dark appearance" })).toBeInTheDocument();
  });

  it("renders page headings and code without changing content", () => {
    render(
      <>
        <PageHeader description="Description" eyebrow="Reference" title="A heading" />
        <CodeBlock label="Terminal">npm run dev</CodeBlock>
      </>,
    );
    expect(screen.getByRole("heading", { name: "A heading" })).toBeInTheDocument();
    expect(screen.getByText("npm run dev")).toBeInTheDocument();
  });

  it("renders internal documentation cards", () => {
    render(
      <DocLinkCard description="Learn the system" eyebrow="Read" title="Architecture" to="/architecture" />,
      { wrapper: MemoryRouter },
    );
    expect(screen.getByRole("link", { name: /Architecture/ })).toHaveAttribute("href", "/architecture");
  });

  it("renders support labels and exact totals", () => {
    render(
      <>
        <SupportBadge level="partial" />
        <SupportSummary
          integrations={[
            integrationFixture(),
            integrationFixture({ domain: "partial", level: "partial" }),
          ]}
        />
      </>,
    );
    expect(screen.getAllByText("Partial")).toHaveLength(2);
    expect(screen.getAllByText("1", { selector: "dd" })).toHaveLength(2);
  });

  it("reports search and support filter changes", async () => {
    const onQueryChange = vi.fn();
    const onLevelChange = vi.fn();
    render(
      <CompatibilityFilters
        level="all"
        onLevelChange={onLevelChange}
        onQueryChange={onQueryChange}
        query=""
      />,
    );
    await userEvent.type(screen.getByRole("searchbox", { name: "Search integrations" }), "Z-Wave");
    await userEvent.click(screen.getByRole("button", { name: "Supported" }));
    expect(onQueryChange).toHaveBeenLastCalledWith("e");
    expect(onLevelChange).toHaveBeenCalledWith("supported");
  });

  it("renders a compact integration card with its upstream reference", () => {
    render(<IntegrationCard integration={integrationFixture()} />);
    expect(screen.getByRole("heading", { name: "Test Device" })).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Home Assistant" })).toHaveAttribute(
      "href",
      "https://www.home-assistant.io/integrations/test_device",
    );
  });
});
