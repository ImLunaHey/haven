import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import AutomationTriggerFields from "./AutomationTriggerFields";
import type { AutomationSensor } from "./automationEditorModel";

afterEach(cleanup);

function props() {
  return {
    triggerType: "time" as const,
    triggerCapability: "",
    threshold: 24,
    eventValue: "",
    time: "22:30",
    days: ["mon"],
    triggerMode: "away" as const,
    triggerCamera: "",
    cameraEventKind: "smart_detection" as const,
    cameraDetection: "person" as const,
    mediaDevice: "",
    mediaState: "playing" as const,
    sensors: [],
    numericSensors: [],
    booleanSensors: [],
    eventSensors: [],
    cameras: [],
    mediaSessions: [],
    onTriggerTypeChange: vi.fn(),
    onTriggerCapabilityChange: vi.fn(),
    onThresholdChange: vi.fn(),
    onEventValueChange: vi.fn(),
    onTimeChange: vi.fn(),
    onDaysChange: vi.fn(),
    onTriggerModeChange: vi.fn(),
    onTriggerCameraChange: vi.fn(),
    onCameraEventKindChange: vi.fn(),
    onCameraDetectionChange: vi.fn(),
    onMediaDeviceChange: vi.fn(),
    onMediaStateChange: vi.fn(),
  };
}

describe("AutomationTriggerFields", () => {
  it("updates the trigger type and schedule", () => {
    const values = props();
    render(<AutomationTriggerFields {...values} />);

    fireEvent.change(screen.getByLabelText("Trigger type"), { target: { value: "manual" } });
    fireEvent.change(screen.getByLabelText("Scheduled time"), { target: { value: "21:00" } });
    fireEvent.click(screen.getByRole("button", { name: "Tuesday" }));

    expect(values.onTriggerTypeChange).toHaveBeenCalledWith("manual");
    expect(values.onTimeChange).toHaveBeenCalledWith("21:00");
    expect(values.onDaysChange).toHaveBeenCalledWith(["mon", "tue"]);
  });

  it("offers natural direction choices for rotary automation triggers", () => {
    const values = props();
    const rotary = {
      room: { id: "office", home_id: "home", area_id: null, name: "Office", devices: [] },
      device: { id: "wheel", room_id: "office", name: "Scroll wheel", available: true, metadata: { protocol: "matter", integration: "matter", address: "matter:7", manufacturer: "IKEA", model: "BILRESA", last_seen: null, energy_role: null, helper: null }, capabilities: [] },
      capability: { id: "dial", name: "Channel 1 dial", kind: "dimmer_event", writable: false, unit: null, value: "clockwise_3", state_class: null, options: [], constraints: null },
    } as AutomationSensor;
    render(<AutomationTriggerFields {...values} triggerType="event_received" triggerCapability="dial" eventSensors={[rotary]} />);

    expect(screen.getByRole("option", { name: "turns either direction" })).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Event value"), { target: { value: "counterclockwise_*" } });
    expect(values.onEventValueChange).toHaveBeenCalledWith("counterclockwise_*");
  });
});
