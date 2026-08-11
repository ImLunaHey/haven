import { screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { data, lounge, wrap } from "../test/componentTestHarness";
import HomeRoomList from "./HomeRoomList";

it("shows relevant rooms as a responsive home narrative", () => {
  wrap(
    <HomeRoomList
      context={{ mode: "home", occupied_rooms: ["Lounge"], people: [], evidence: "Home", next_action: "Watching", since: new Date().toISOString(), manual_until: null }}
      rooms={[lounge, { id: "empty", area_id: null, name: "Empty", devices: [] }, ...data.home.rooms.filter((room) => room.name === "Outside")]}
    />,
  );

  expect(screen.getByRole("link", { name: /Lounge/ })).toHaveAttribute("href", "/rooms/r1");
  expect(screen.getByText("Occupied")).toBeInTheDocument();
  expect(screen.queryByText("Empty")).not.toBeInTheDocument();
  expect(screen.queryByText("Outside")).not.toBeInTheDocument();
});
