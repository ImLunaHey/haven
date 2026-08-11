import "../test/componentTestHarness";
import { screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import { wrap } from "../test/componentTestHarness";
import SunPanel from "./SunPanel";

describe("SunPanel", () => {
  beforeEach(() => {
    const future = (minutes: number) => new Date(Date.now() + minutes * 60_000).toISOString();
    vi.mocked(api.sun).mockResolvedValue({
      generated_at: new Date().toISOString(),
      state: "above_horizon",
      elevation: 31.42,
      azimuth: 224.8,
      rising: false,
      next_dawn: future(1_000),
      next_sunrise: future(1_100),
      next_noon: future(1_300),
      next_sunset: future(75),
      next_dusk: future(105),
      next_midnight: future(420),
    });
  });

  it("renders live solar geometry and automation context", async () => {
    wrap(<SunPanel />);
    expect(await screen.findByText("Daylight is active")).toBeInTheDocument();
    expect(screen.getByText("Sunset in 1 hr 15 min")).toBeInTheDocument();
    expect(screen.getByText("31.4°")).toBeInTheDocument();
    expect(screen.getByRole("img", { name: /31.4 degrees elevation/ })).toBeInTheDocument();
    expect(screen.getByText(/automations can use these live solar capabilities/i)).toBeInTheDocument();
  });

  it("explains the hot-reloadable location setup when unconfigured", async () => {
    vi.mocked(api.sun).mockResolvedValue(null);
    wrap(<SunPanel />);
    expect(await screen.findByText("Sun & daylight")).toBeInTheDocument();
    expect(screen.getByText("household.latitude")).toBeInTheDocument();
    expect(screen.queryByRole("button")).not.toBeInTheDocument();
  });
});
