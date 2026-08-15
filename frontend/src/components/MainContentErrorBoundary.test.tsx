import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import MainContentErrorBoundary from "./MainContentErrorBoundary";

function BrokenContent(): never {
  throw new Error("page failed");
}

function FirefoxStyleBrokenContent(): never {
  const error = new Error("owner request failed");
  error.stack = "FirefoxStyleBrokenContent@https://haven.test/page.tsx:8:9";
  throw error;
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

it("retains the error message when a browser stack omits it", () => {
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  render(
    <MainContentErrorBoundary showDetails>
      <FirefoxStyleBrokenContent />
    </MainContentErrorBoundary>,
  );

  expect(screen.getByText(/Error: owner request failed/)).toBeInTheDocument();
  expect(screen.getByText(/FirefoxStyleBrokenContent@https:\/\/haven.test/)).toBeInTheDocument();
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
