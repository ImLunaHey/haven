import { screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { data, wrap } from "../test/componentTestHarness";
import HomeAutomationCard from "./HomeAutomationCard";

it("explains what the automated home is currently handling", () => {
  wrap(<HomeAutomationCard activity={[]} automations={data.automations} />);

  expect(screen.getByRole("heading", { name: "1 active automation" })).toBeInTheDocument();
  expect(screen.getByRole("link", { name: "See behaviours" })).toHaveAttribute("href", "/automations");
});

it("offers a purposeful empty state", () => {
  wrap(<HomeAutomationCard activity={[]} automations={[]} />);

  expect(screen.getByRole("heading", { name: "Ready to automate" })).toBeInTheDocument();
  expect(screen.getByRole("link", { name: "Create an automation" })).toHaveAttribute("href", "/automations");
});
