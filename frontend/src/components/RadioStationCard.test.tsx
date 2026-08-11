import "../test/componentTestHarness";
import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { RadioStation } from "../types";
import { wrap } from "../test/componentTestHarness";
import RadioStationCard from "./RadioStationCard";

const station: RadioStation = {
  id: "station",
  name: "Haven FM",
  homepage: "https://radio.example",
  artwork_url: null,
  tags: ["ambient", "electronic"],
  country: "United Kingdom",
  country_code: "GB",
  language: "english",
  codec: "MP3",
  bitrate_kbps: 192,
  votes: 40,
  click_count: 900,
};

describe("RadioStationCard", () => {
  it("centres fallback identity and starts a playable station", async () => {
    const onPlay = vi.fn();
    wrap(<RadioStationCard station={station} canPlay starting={false} onPlay={onPlay} />);
    expect(screen.getByRole("heading", { name: "Haven FM" })).toBeInTheDocument();
    expect(screen.getByText("MP3 · 192 kbps")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Play Haven FM" }));
    expect(onPlay).toHaveBeenCalledOnce();
  });

  it("keeps play disabled until a renderer is selected", () => {
    wrap(<RadioStationCard station={station} canPlay={false} starting={false} onPlay={vi.fn()} />);
    expect(screen.getByRole("button", { name: "Play Haven FM" })).toBeDisabled();
    expect(screen.getByText("Choose a renderer")).toBeInTheDocument();
  });
});
