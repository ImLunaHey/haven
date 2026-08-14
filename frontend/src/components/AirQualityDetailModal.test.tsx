import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { cap } from "../test/componentTestHarness";
import AirQualityDetailModal from "./AirQualityDetailModal";

it("shows every quality level, highlights the current assessment, and exposes pollutants", async () => {
  const onClose = vi.fn();
  render(
    <AirQualityDetailModal
      carbonDioxide={cap("co2", "carbon_dioxide", 932, "ppm")}
      onClose={onClose}
      pm25={cap("pm25", "pm25", 28, "µg/m³")}
      quality={cap("quality", "air_quality", "poor")}
      roomName="Office"
    />,
  );

  expect(screen.getByRole("region", { name: "Air quality" })).toHaveTextContent("Office · live sensor assessment");
  expect(screen.getByText("Level 4 of 6")).toBeInTheDocument();
  expect(screen.getByText("Extremely poor")).toBeInTheDocument();
  expect(screen.getByText("932.0ppm")).toBeInTheDocument();
  expect(screen.getByText("28.0µg/m³")).toBeInTheDocument();
  expect(screen.getByText("You are here").closest("[aria-current='true']")).toHaveTextContent("Poor");

  await userEvent.click(screen.getByRole("button", { name: "Close" }));
  expect(onClose).toHaveBeenCalledOnce();
});
