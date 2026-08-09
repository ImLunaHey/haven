import { render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import MainContentErrorBoundary from "./MainContentErrorBoundary";

function BrokenContent(): never {
  throw new Error("page failed");
}

afterEach(() => {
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
});
