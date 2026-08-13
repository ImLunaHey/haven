import "../test/componentTestHarness";
import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import { wrap } from "../test/componentTestHarness";
import HomePsnCard from "./HomePsnCard";

it("shows account-wide PlayStation activity without assigning it to a room", async () => {
  wrap(<HomePsnCard />);

  const card = await screen.findByLabelText("PlayStation activity");
  expect(within(card).getByRole("heading", { name: "Astro's Playroom" })).toBeInTheDocument();
  expect(within(card).getByText("Online")).toBeInTheDocument();
  expect(within(card).getByText(/HavenPlayer · PS5 · Playing now/)).toBeInTheDocument();
  expect(within(card).getByText("123")).toBeInTheDocument();
  expect(within(card).getByText("17")).toBeInTheDocument();
  expect(within(card).getByText("PS Plus")).toBeInTheDocument();
});

it("opens the full account activity and trophy breakdown from the card", async () => {
  wrap(<HomePsnCard />);

  await userEvent.click(await screen.findByRole("button", { name: "Open PlayStation activity details" }));
  const dialog = screen.getByRole("dialog", { name: "PlayStation activity" });
  expect(within(dialog).getByText("Astro's Playroom")).toBeInTheDocument();
  expect(within(dialog).getByText("PlayStation Plus active")).toBeInTheDocument();
  expect(within(dialog).getByText("17 trophies earned")).toBeInTheDocument();
  expect(within(dialog).getByRole("heading", { name: "A Great Height" })).toBeInTheDocument();
  expect(within(dialog).getByText("Reached the summit.")).toBeInTheDocument();
  expect(within(dialog).getByText("Astro's Playroom · PS5")).toBeInTheDocument();
  expect(within(dialog).getByText("Earned by 12.5% of players")).toBeInTheDocument();
  expect(within(within(dialog).getByText("Platinum").parentElement!).getByText("1")).toBeInTheDocument();
  expect(within(dialog).getByText("2")).toBeInTheDocument();
  expect(within(dialog).getByText("4")).toBeInTheDocument();
  expect(within(dialog).getByText("10")).toBeInTheDocument();
  expect(within(dialog).getByText(/Physical consoles stay assigned to their own rooms/)).toBeInTheDocument();

  await userEvent.click(within(dialog).getByRole("button", { name: "Close" }));
  expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
});

it("keeps an unknown trophy level absent instead of presenting recorded zero", async () => {
  vi.mocked(api.psnOverview).mockResolvedValueOnce({
    available: true,
    online_id: "HavenPlayer",
    online: false,
    current_game: null,
    active_platform: null,
    playstation_plus: true,
    registered_console_count: 1,
    trophy_level: null,
    trophy_progress: 42,
    bronze_trophies: 10,
    silver_trophies: 4,
    gold_trophies: 2,
    platinum_trophies: 1,
    latest_trophy: null,
    last_online: null,
    updated_at: "2026-08-12T12:01:00Z",
  });
  wrap(<HomePsnCard />);

  const card = await screen.findByLabelText("PlayStation activity");
  expect(within(card).getByText("—")).toBeInTheDocument();
  expect(within(card).queryByText("0")).not.toBeInTheDocument();
});

it("labels retained activity as reconnecting when the provider is unavailable", async () => {
  vi.mocked(api.psnOverview).mockResolvedValueOnce({
    available: false,
    online_id: "HavenPlayer",
    online: true,
    current_game: "Astro's Playroom",
    active_platform: "PS5",
    playstation_plus: true,
    registered_console_count: 1,
    trophy_level: 123,
    trophy_progress: 42,
    bronze_trophies: 10,
    silver_trophies: 4,
    gold_trophies: 2,
    platinum_trophies: 1,
    latest_trophy: null,
    last_online: "2026-08-12T12:00:00Z",
    updated_at: "2026-08-12T12:01:00Z",
  });
  wrap(<HomePsnCard />);

  expect(await screen.findByText("Reconnecting")).toBeInTheDocument();
  expect(screen.getByRole("heading", { name: "Astro's Playroom" })).toBeInTheDocument();
});
