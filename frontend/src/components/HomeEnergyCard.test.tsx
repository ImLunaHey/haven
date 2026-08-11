import "../test/componentTestHarness";
import { screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import { wrap } from "../test/componentTestHarness";
import HomeEnergyCard from "./HomeEnergyCard";

it("summarises live consumption, generation, and the largest device load", async () => {
  wrap(<HomeEnergyCard />);

  expect(await screen.findByRole("heading", { name: "204 W" })).toBeInTheDocument();
  expect(screen.getByText("1.42 kW solar generation")).toBeInTheDocument();
  expect(screen.getByText("4.82 kWh today")).toBeInTheDocument();
  expect(screen.getByText("Top load: Network Rack · 72 W")).toBeInTheDocument();
  expect(screen.getByRole("link", { name: "Explore energy" })).toHaveAttribute("href", "/energy");
});

it("stays quiet while energy data is unavailable", async () => {
  vi.mocked(api.energy).mockRejectedValueOnce(new Error("unavailable"));
  const { container } = wrap(<HomeEnergyCard />);

  await vi.waitFor(() => expect(api.energy).toHaveBeenCalled());
  expect(container).toBeEmptyDOMElement();
});
