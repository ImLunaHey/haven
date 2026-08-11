import { screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { data, wrap } from "../test/componentTestHarness";
import HomeStatusCard from "./HomeStatusCard";

it("turns live household state into a calm home summary", () => {
  wrap(
    <HomeStatusCard
      context={{
        mode: "home",
        occupied_rooms: ["Lounge"],
        people: [{ id: "luna", name: "Luna", state: "home", source: "network" }],
        evidence: "Luna is home and the Lounge is occupied.",
        next_action: "Haven will keep adapting.",
        since: new Date().toISOString(),
        manual_until: null,
      }}
      home={data.home}
      loading={false}
      notifications={[]}
    />,
  );

  expect(screen.getByRole("heading", { name: "Everything is settled" })).toBeInTheDocument();
  expect(screen.getByText("22.1°C")).toBeInTheDocument();
  expect(screen.getByText("15.0°C")).toBeInTheDocument();
  expect(screen.queryByText("Alerts")).not.toBeInTheDocument();
});

it("promotes unread attention without manufacturing a metric", () => {
  wrap(
    <HomeStatusCard
      home={data.home}
      loading={false}
      notifications={[{ id: "alert", message: "Door open", read: false, created_at: new Date().toISOString() }]}
    />,
  );

  expect(screen.getByRole("heading", { name: "One thing needs attention" })).toBeInTheDocument();
  expect(screen.getByText("Alert")).toBeInTheDocument();
});
