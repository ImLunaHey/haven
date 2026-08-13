import "../test/componentTestHarness";
import { screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { cap, data, metadata, wrap } from "../test/componentTestHarness";
import HomeStatusCard from "./HomeStatusCard";

it("averages available indoor rooms and shows the worst current air quality", () => {
  const office = {
    id: "office",
    area_id: "inside",
    name: "Office",
    devices: [{
      id: "office-sensor",
      room_id: "office",
      name: "Office sensor",
      available: true,
      metadata,
      capabilities: [
        cap("office-temperature", "temperature", 24, "°C"),
        cap("office-air", "air_quality", "good"),
      ],
    }],
  };
  const lounge = {
    id: "lounge",
    area_id: "inside",
    name: "Lounge",
    devices: [
      {
        id: "lounge-sensor",
        room_id: "lounge",
        name: "Lounge sensor",
        available: true,
        metadata,
        capabilities: [
          cap("lounge-temperature", "temperature", 20, "°C"),
          cap("lounge-air", "air_quality", "poor"),
        ],
      },
      {
        id: "missing-sensor",
        room_id: "lounge",
        name: "Unavailable sensor",
        available: false,
        metadata,
        capabilities: [
          cap("missing-temperature", "temperature", 0, "°C"),
          cap("missing-air", "air_quality", "extremely_poor"),
        ],
      },
    ],
  };

  wrap(<HomeStatusCard context={undefined} home={{ ...data.home, rooms: [office, lounge] }} loading={false} notifications={[]} />);

  expect(screen.getByText("22.0°C")).toBeInTheDocument();
  expect(screen.getByText("Indoor average")).toBeInTheDocument();
  expect(screen.getByText("Poor")).toBeInTheDocument();
  expect(screen.getByText("Air quality · worst room")).toBeInTheDocument();
  expect(screen.queryByText("24.0°C")).not.toBeInTheDocument();
});

it("preserves a genuine zero temperature in the indoor average", () => {
  const room = (id: string, value: number) => ({
    id,
    area_id: "inside",
    name: id,
    devices: [{
      id: `${id}-sensor`,
      room_id: id,
      name: `${id} sensor`,
      available: true,
      metadata,
      capabilities: [cap(`${id}-temperature`, "temperature", value, "°C")],
    }],
  });

  wrap(<HomeStatusCard context={undefined} home={{ ...data.home, rooms: [room("Cold room", 0), room("Warm room", 20)] }} loading={false} notifications={[]} />);

  expect(screen.getByText("10.0°C")).toBeInTheDocument();
});
