import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import AutomationConditionFields from "./AutomationConditionFields";

afterEach(cleanup);

function props() {
  return {
    conditionType: "comparison" as const,
    conditionCapability: "",
    conditionLeftCapability: "",
    conditionRightCapability: "",
    conditionMargin: 2,
    conditionValue: 20,
    conditionOperator: "greater_than" as const,
    conditionRoom: "",
    conditionOccupied: true,
    conditionMode: "home" as const,
    conditionStart: "18:00",
    conditionEnd: "23:59",
    sunOffset: 0,
    numericSensors: [],
    rooms: [],
    onConditionTypeChange: vi.fn(),
    onConditionCapabilityChange: vi.fn(),
    onConditionLeftCapabilityChange: vi.fn(),
    onConditionRightCapabilityChange: vi.fn(),
    onConditionMarginChange: vi.fn(),
    onConditionValueChange: vi.fn(),
    onConditionOperatorChange: vi.fn(),
    onConditionRoomChange: vi.fn(),
    onConditionOccupiedChange: vi.fn(),
    onConditionModeChange: vi.fn(),
    onConditionStartChange: vi.fn(),
    onConditionEndChange: vi.fn(),
    onSunOffsetChange: vi.fn(),
  };
}

describe("AutomationConditionFields", () => {
  it("updates the condition type, operator, and value", () => {
    const values = props();
    render(<AutomationConditionFields {...values} />);

    fireEvent.change(screen.getByLabelText("Condition type"), { target: { value: "none" } });
    fireEvent.change(screen.getByLabelText("Condition operator"), { target: { value: "less_than" } });
    fireEvent.change(screen.getByLabelText("Condition value"), { target: { value: "18" } });

    expect(values.onConditionTypeChange).toHaveBeenCalledWith("none");
    expect(values.onConditionOperatorChange).toHaveBeenCalledWith("less_than");
    expect(values.onConditionValueChange).toHaveBeenCalledWith(18);
  });
});
