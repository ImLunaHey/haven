import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Capability, Device, Room, Value } from "../types";
import ActionCapabilityValueField from "./ActionCapabilityValueField";
import type { AutomationSensor } from "./automationEditorModel";

afterEach(cleanup);

function sensor(value: Value, options: string[] = []): AutomationSensor {
  const capability: Capability = {
    id: "capability-1",
    kind: "switch",
    name: "Control",
    writable: true,
    unit: null,
    value,
    state_class: null,
    options,
  };
  const device: Device = {
    id: "device-1",
    room_id: "room-1",
    name: "Device",
    available: true,
    capabilities: [capability],
    metadata: {
      protocol: null,
      integration: null,
      address: null,
      manufacturer: null,
      model: null,
      last_seen: null,
      energy_role: null,
    },
  };
  const room: Room = {
    id: "room-1",
    area_id: null,
    name: "Room",
    devices: [device],
  };
  return { locationName: room.name, device, capability };
}

describe("ActionCapabilityValueField", () => {
  it.each([
    { current: true as Value, change: "off", expected: false },
    { current: 42 as Value, change: "7", expected: 7 },
    { current: "quiet" as Value, change: "boost", expected: "boost", options: ["quiet", "boost"] },
    { current: "initial" as Value, change: "updated", expected: "updated" },
  ])("edits $current capability values", ({ current, change, expected, options = [] }) => {
    const onChange = vi.fn();
    render(
      <ActionCapabilityValueField
        actionIndex={0}
        control={sensor(current, options)}
        value={current}
        onChange={onChange}
      />,
    );

    fireEvent.change(screen.getByLabelText("Action 1 value"), { target: { value: change } });
    expect(onChange).toHaveBeenCalledWith(expected);
  });

  it("edits multi-select capability values", () => {
    const onChange = vi.fn();
    render(
      <ActionCapabilityValueField
        actionIndex={1}
        control={sensor(["office"], ["office", "lounge"])}
        value={["office"]}
        onChange={onChange}
      />,
    );

    const select = screen.getByLabelText<HTMLSelectElement>("Action 2 value");
    select.options[0].selected = false;
    select.options[1].selected = true;
    fireEvent.change(select);
    expect(onChange).toHaveBeenCalledWith(["lounge"]);
  });

  it("uses the typed firmware effect editor for automation actions", () => {
    const onChange = vi.fn();
    const effect: Value = { mode: "off", speed_ms: 3_000, remaining_seconds: 0, direction: null, palette: [] };
    const control = sensor(effect, ["off", "move"]);
    control.capability.kind = "lighting_effect";
    render(
      <ActionCapabilityValueField
        actionIndex={0}
        control={control}
        value={effect}
        onChange={onChange}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Move" }));
    expect(onChange).toHaveBeenCalledWith(expect.objectContaining({ mode: "move", direction: "forward" }));
  });

  it("uses the typed button configuration editor for automation actions", () => {
    const onChange = vi.fn();
    const configuration: Value = {
      haptic_duration_ms: 80,
      backlight_on_color: { hue: 220, saturation: 70, brightness: 60, kelvin: 3500 },
      backlight_off_color: { hue: 220, saturation: 35, brightness: 8, kelvin: 3500 },
    };
    const control = sensor(configuration);
    control.capability.kind = "button_configuration";
    render(
      <ActionCapabilityValueField
        actionIndex={0}
        control={control}
        value={configuration}
        onChange={onChange}
      />,
    );
    fireEvent.click(screen.getByRole("button", { name: "Strong" }));
    expect(onChange).toHaveBeenCalledWith(expect.objectContaining({ haptic_duration_ms: 160 }));
  });
});
