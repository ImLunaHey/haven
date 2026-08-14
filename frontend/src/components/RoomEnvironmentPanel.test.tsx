import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { cap, lounge, wrap } from "../test/componentTestHarness";
import RoomEnvironmentPanel from "./RoomEnvironmentPanel";

const office = {
  ...lounge,
  id: "office",
  name: "Office",
  devices: [
    {
      ...lounge.devices[0],
      id: "air-sensor",
      room_id: "office",
      name: "Air Quality Sensor",
      capabilities: [
        cap("temperature", "temperature", 27.1, "°C"),
        cap("humidity", "humidity", 40.4, "%"),
        cap("co2", "carbon_dioxide", 405, "ppm"),
        cap("pm25", "pm25", 9, "µg/m³"),
        cap("quality", "air_quality", "good"),
      ],
    },
    {
      ...lounge.devices[0],
      id: "light-sensor",
      room_id: "office",
      name: "Office Light Sensor",
      capabilities: [cap("illuminance", "illuminance", 18, "lx")],
    },
  ],
};

it("exposes every room air-quality reading and switches chart ranges", async () => {
  wrap(<RoomEnvironmentPanel room={office} />);

  expect(screen.getByText("Good air")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "CO₂: 405.0ppm" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "PM2.5: 9.0µg/m³" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Light: 18.0lx" })).toBeInTheDocument();
  const initialChartHost = (await screen.findByRole("img", { name: "temperature history chart for the last 24 hours" })).closest(".ts-chart-host");
  await userEvent.click(screen.getByRole("button", { name: "CO₂: 405.0ppm" }));
  expect((await screen.findByRole("img", { name: "carbon_dioxide history chart for the last 24 hours" })).closest(".ts-chart-host")).toBe(initialChartHost);
  await userEvent.click(screen.getByRole("button", { name: "7 days" }));
  expect(await screen.findByText("7 day history")).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Lifetime" }));
  expect(await screen.findByText("Lifetime history")).toBeInTheDocument();
});

it("opens the air-quality scale at the sensor-reported level", async () => {
  const poorOffice = {
    ...office,
    devices: office.devices.map((device) => device.id === "air-sensor" ? {
      ...device,
      capabilities: device.capabilities.map((capability) =>
        capability.kind === "air_quality" ? { ...capability, value: "poor" } : capability),
    } : device),
  };
  wrap(<RoomEnvironmentPanel room={poorOffice} />);

  await userEvent.click(screen.getByRole("button", { name: "Open air quality details: Poor" }));

  expect(screen.getByRole("dialog")).toHaveTextContent("Level 4 of 6");
  expect(screen.getByRole("dialog")).toHaveTextContent("405.0ppm");
  expect(screen.getByRole("dialog")).toHaveTextContent("9.0µg/m³");
});
