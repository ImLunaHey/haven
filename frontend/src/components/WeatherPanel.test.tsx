import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { wrap } from "../test/componentTestHarness";
import WeatherPanel from "./WeatherPanel";

describe("WeatherPanel", () => {
  it("presents provider-neutral current conditions and daily forecast summaries", async () => {
    wrap(<WeatherPanel />);

    expect(await screen.findByText("Outside now")).toBeInTheDocument();
    expect(screen.getAllByText("15.2°C").length).toBeGreaterThan(0);
    expect(screen.getByText("60%")).toBeInTheDocument();
    expect(screen.getByText("1016 hPa")).toBeInTheDocument();
    expect(screen.getByText("40%")).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Next 6 days" })).toBeInTheDocument();
    expect(screen.getAllByRole("button", { name: /forecast details/ })).toHaveLength(6);
  });

  it("opens a selected day's hourly chart in an accessible dialog", async () => {
    wrap(<WeatherPanel />);

    const dayCards = await screen.findAllByRole("button", { name: /forecast details/ });
    await userEvent.click(dayCards[0]);

    const dialog = screen.getByRole("dialog", { name: "Weather forecast details" });
    expect(within(dialog).getByRole("img", { name: /Temperature forecast chart for/ })).toBeInTheDocument();
    expect(within(dialog).getByLabelText("Forecast summary")).toBeInTheDocument();
    await userEvent.click(within(dialog).getByRole("button", { name: "Close" }));
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("opens the matching trend when a current metric is selected", async () => {
    wrap(<WeatherPanel />);

    await userEvent.click(await screen.findByRole("button", { name: "Open humidity forecast chart" }));
    const dialog = screen.getByRole("dialog", { name: "Weather forecast details" });
    expect(within(dialog).getByRole("img", { name: /Humidity forecast chart/ })).toBeInTheDocument();
    await userEvent.click(within(dialog).getByRole("button", { name: "Rain chance" }));
    expect(within(dialog).getByRole("img", { name: /Rain chance forecast chart/ })).toBeInTheDocument();
  });
});
