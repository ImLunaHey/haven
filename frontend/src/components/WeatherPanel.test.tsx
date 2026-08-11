import { screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { wrap } from "../test/componentTestHarness";
import WeatherPanel from "./WeatherPanel";

describe("WeatherPanel", () => {
  it("presents provider-neutral current conditions and forecast detail", async () => {
    wrap(<WeatherPanel />);

    expect(await screen.findAllByText("15.2°C")).toHaveLength(2);
    expect(screen.getByText("74%")).toBeInTheDocument();
    expect(screen.getByText("1024 hPa")).toBeInTheDocument();
    expect(screen.getByText("43%")).toBeInTheDocument();
    expect(screen.getByText("Next 48 hours")).toBeInTheDocument();
  });
});
