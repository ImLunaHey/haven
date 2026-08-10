import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import AutomationTriggerFields from "./AutomationTriggerFields";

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
});
