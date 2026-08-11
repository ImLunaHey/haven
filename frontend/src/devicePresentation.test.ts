import { describe, expect, it } from "vitest";
import { Droplets, Sun } from "lucide-react";
import type { Automation, Device, Scene } from "./types";
import {
  formatCapabilityValue,
  formatCapabilityStateValue,
  deviceIcon,
  historicalCapabilities,
  relatedAutomations,
  relatedScenes,
} from "./devicePresentation";

const device: Device = {
  id: "lamp",
  room_id: "lounge",
  name: "Floor Lamp",
  available: true,
  metadata: {
    protocol: null,
    integration: null,
    address: null,
    manufacturer: null,
    model: null,
    last_seen: null,
    energy_role: null,
  },
  capabilities: [
    { id: "lamp-switch", kind: "switch", name: "Switch", writable: true, unit: null, value: true, state_class: null, options: [] },
    { id: "lamp-power", kind: "power", name: "Power", writable: false, unit: "W", value: 4.25, state_class: "measurement", options: [] },
  ],
};

describe("device presentation", () => {
  it("formats typed capability values", () => {
    expect(formatCapabilityValue(device.capabilities[0])).toBe("On");
    expect(formatCapabilityValue(device.capabilities[1])).toBe("4.3W");
    expect(formatCapabilityStateValue({
      tiles: [{
        index: 0,
        width: 2,
        height: 1,
        x: 0,
        y: 0,
        colors: [
          { hue: 20, saturation: 50, brightness: 60, kelvin: 3_500 },
          { hue: 30, saturation: 50, brightness: 60, kelvin: 3_500 },
        ],
      }],
    })).toBe("1 panel · 2 pixels");
    expect(formatCapabilityStateValue({
      haptic_duration_ms: 80,
      backlight_on_color: { hue: 220, saturation: 70, brightness: 60, kelvin: 3_500 },
      backlight_off_color: { hue: 220, saturation: 35, brightness: 8, kelvin: 3_500 },
    })).toBe("Button backlight · 80ms haptics");
  });

  it("selects numeric history capabilities", () => {
    expect(historicalCapabilities(device).map((capability) => capability.id)).toEqual(["lamp-power"]);
  });

  it("presents a battery-powered leak sensor by its safety purpose", () => {
    expect(deviceIcon({
      ...device,
      capabilities: [
        { ...device.capabilities[1], id: "battery", kind: "battery", name: "Battery", unit: "%", value: 82 },
        { ...device.capabilities[0], id: "leak", kind: "moisture_detected", name: "Water leak", writable: false, value: false },
      ],
    })).toBe(Droplets);
  });

  it("presents a battery-powered illuminance sensor by its purpose", () => {
    expect(deviceIcon({
      ...device,
      capabilities: [
        { ...device.capabilities[1], id: "battery", kind: "battery", name: "Battery", unit: "%", value: 85 },
        { ...device.capabilities[1], id: "illuminance", kind: "illuminance", name: "Illuminance", unit: "lx", value: 1 },
      ],
    })).toBe(Sun);
  });

  it("finds automations and scenes that use the device", () => {
    const automations: Automation[] = [{
      id: "rule",
      name: "Lamp rule",
      enabled: true,
      trigger: { type: "manual" },
      conditions: [],
      actions: [{ type: "set_capability", device_id: device.id, capability_id: "lamp-switch", value: false }],
      cooldown_seconds: 0,
      policy: {
        for_seconds: 0,
        hysteresis: 0,
        execution_mode: "single",
        max_runtime_seconds: 300,
        retry_attempts: 0,
        retry_delay_seconds: 5,
      },
      last_run: null,
    }];
    const scenes: Scene[] = [{
      id: "scene",
      name: "Good night",
      icon: "moon",
      actions: [{ device_id: device.id, capability_id: "lamp-switch", value: false }],
    }];
    expect(relatedAutomations(device, automations)).toHaveLength(1);
    expect(relatedScenes(device, scenes)).toHaveLength(1);
  });
});
