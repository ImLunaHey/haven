import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import MainContentErrorBoundary from "./MainContentErrorBoundary";

function BrokenContent(): never {
  throw new Error("page failed");
}

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

it("keeps a useful main-content fallback visible when a page throws", () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  render(
    <MainContentErrorBoundary>
      <BrokenContent />
    </MainContentErrorBoundary>,
  );

  expect(screen.getByText("This page hit a problem")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Reload page" })).toBeEnabled();
  expect(screen.queryByText("Crash details")).not.toBeInTheDocument();
});

it("shows exact crash diagnostics when the caller allows them", async () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  render(
    <MainContentErrorBoundary showDetails>
      <BrokenContent />
    </MainContentErrorBoundary>,
  );

  expect(screen.getByText("Crash details")).toBeInTheDocument();
  expect(screen.getByText(/Error: page failed/)).toBeInTheDocument();
  expect(await screen.findByText(/React component stack:/)).toBeInTheDocument();
});

it("recovers when navigation mounts a boundary for the next complete route", () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  const { rerender } = render(
    <MainContentErrorBoundary key="/settings">
      <BrokenContent />
    </MainContentErrorBoundary>,
  );

  expect(screen.getByText("This page hit a problem")).toBeInTheDocument();
  rerender(
    <MainContentErrorBoundary key="/settings#system">
      <p>System settings recovered</p>
    </MainContentErrorBoundary>,
  );
  expect(screen.getByText("System settings recovered")).toBeInTheDocument();
});
