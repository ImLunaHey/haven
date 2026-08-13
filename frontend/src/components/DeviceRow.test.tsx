import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { Capability, Device, LightMatrix } from "../types";
import { wrap } from "../test/componentTestHarness";
import DeviceRow from "./DeviceRow";

const color = { hue: 20, saturation: 80, brightness: 60, kelvin: 3_500 };
const matrix: LightMatrix = {
  tiles: [
    { index: 0, width: 1, height: 1, x: 0, y: 0, colors: [color] },
    { index: 1, width: 1, height: 1, x: 1, y: 0, colors: [color] },
  ],
};
const capability: Capability = {
  id: "matrix",
  kind: "light_matrix",
  name: "Light matrix",
  writable: true,
  unit: null,
  value: matrix,
  state_class: null,
  options: [],
  constraints: null,
};
const device: Device = {
  id: "tile",
  room_id: "lounge",
  name: "Light panels",
  available: true,
  metadata: {
    protocol: "lifx",
    integration: "lifx",
    address: "lifx:tile:light",
    manufacturer: "LIFX",
    model: "Tile",
    last_seen: null,
    energy_role: null,
    helper: null,
  },
  capabilities: [capability],
};

it("summarises structured lighting without coercing it into a text command", () => {
  const onOpen = vi.fn();
  wrap(<DeviceRow device={device} onOpen={onOpen} />);

  expect(screen.getByText("2 panels")).toBeInTheDocument();
  expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Send" })).not.toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Open Light panels details" })).toBeInTheDocument();
});

it("shows an air-quality reading without a misleading display power button", () => {
  const sensor: Device = {
    ...device,
    id: "air",
    name: "Air Quality Sensor",
    capabilities: [
      { ...capability, id: "display", name: "Display", kind: "switch", value: true },
      { ...capability, id: "quality", name: "Air Quality", kind: "air_quality", value: "good", writable: false },
      { ...capability, id: "co2", name: "Carbon Dioxide", kind: "carbon_dioxide", value: 405, unit: "ppm", writable: false },
    ],
  };

  wrap(<DeviceRow device={sensor} />);

  expect(screen.getByText("good")).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: /Air Quality Sensor Display/ })).not.toBeInTheDocument();
});

it("prioritises a clear leak state over a sensor battery reading", () => {
  const sensor: Device = {
    ...device,
    id: "leak",
    name: "Leak Sensor",
    capabilities: [
      { ...capability, id: "battery", name: "Battery", kind: "battery", value: 82, unit: "%", writable: false },
      { ...capability, id: "leak", name: "Water leak", kind: "moisture_detected", value: false, writable: false },
    ],
  };

  wrap(<DeviceRow device={sensor} />);

  expect(screen.getByText("Clear")).toBeInTheDocument();
  expect(screen.queryByText("82.0%")).not.toBeInTheDocument();
});

it("prioritises illuminance over battery for a light sensor", () => {
  const sensor: Device = {
    ...device,
    id: "light-sensor",
    name: "Office Light Sensor",
    capabilities: [
      { ...capability, id: "battery", name: "Battery", kind: "battery", value: 85, unit: "%", writable: false },
      { ...capability, id: "illuminance", name: "Illuminance", kind: "illuminance", value: 1, unit: "lx", writable: false },
      { ...capability, id: "occupancy", name: "Occupancy", kind: "occupancy", value: true, writable: false },
    ],
  };

  wrap(<DeviceRow device={sensor} />);

  expect(screen.getByText("1lx · Motion detected")).toBeInTheDocument();
  expect(screen.queryByText("85%")).not.toBeInTheDocument();
});

it("summarises a BILRESA dual button as an automation controller", () => {
  const controller: Device = {
    ...device,
    id: "dual-buttons",
    name: "Office Dual Buttons",
    metadata: { ...device.metadata, protocol: "matter", integration: "matter", model: "BILRESA dual button" },
    capabilities: [
      { ...capability, id: "button-1", name: "Button 1", kind: "button_event", value: "press", writable: false },
      { ...capability, id: "button-2", name: "Button 2", kind: "button_event", value: "double_press", writable: false },
      { ...capability, id: "battery", name: "Battery", kind: "battery", value: 92, unit: "%", writable: false },
    ],
  };

  wrap(<DeviceRow device={controller} />);

  expect(screen.getByText("2 automation buttons · 92%")).toBeInTheDocument();
});

it("keeps the Apple TV card compact and opens a focused remote", async () => {
  const appleTv: Device = {
    ...device,
    id: "apple-tv",
    name: "Lounge Apple TV",
    metadata: { ...device.metadata, integration: "apple_tv", protocol: "apple_tv", model: "Apple TV 4K" },
    capabilities: [
      { ...capability, id: "power", name: "Power", kind: "switch", value: true },
      { ...capability, id: "playback", name: "Playback", kind: "media_state", value: "playing", options: ["play", "pause", "stop", "previous", "next"] },
      { ...capability, id: "source", name: "Application", kind: "media_source", value: "YouTube", options: ["Home", "YouTube"] },
      { ...capability, id: "volume", name: "Volume", kind: "media_volume", value: 35, unit: "%" },
    ],
  };

  const onOpen = vi.fn();
  wrap(<DeviceRow device={appleTv} onOpen={onOpen} />);

  expect(screen.getByText("YouTube · Playing")).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Lounge Apple TV power off" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Pause Lounge Apple TV" })).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Open Lounge Apple TV remote" }));
  expect(screen.getByRole("dialog", { name: "Lounge Apple TV remote" })).toBeInTheDocument();
  expect(screen.getByRole("button", { name: "Lounge Apple TV select" })).toBeInTheDocument();
  expect(screen.queryByRole("combobox")).not.toBeInTheDocument();
  expect(onOpen).not.toHaveBeenCalled();
  expect(screen.queryByRole("slider")).not.toBeInTheDocument();

});
