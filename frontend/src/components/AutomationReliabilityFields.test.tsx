import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import AutomationReliabilityFields from "./AutomationReliabilityFields";

afterEach(cleanup);

describe("AutomationReliabilityFields", () => {
  it("shows numeric safeguards and updates policy values", () => {
    const onHysteresisChange = vi.fn();
    const onExecutionModeChange = vi.fn();
    render(
      <AutomationReliabilityFields
        triggerType="numeric_above"
        forSeconds={10}
        hysteresis={2}
        executionMode="single"
        maxRuntimeSeconds={300}
        retryAttempts={1}
        retryDelaySeconds={5}
        onForSecondsChange={vi.fn()}
        onHysteresisChange={onHysteresisChange}
        onExecutionModeChange={onExecutionModeChange}
        onMaxRuntimeSecondsChange={vi.fn()}
        onRetryAttemptsChange={vi.fn()}
        onRetryDelaySecondsChange={vi.fn()}
      />,
    );

    fireEvent.change(screen.getByLabelText("Trigger hysteresis"), { target: { value: "3" } });
    fireEvent.change(screen.getByLabelText("Execution mode"), { target: { value: "queued" } });

    expect(onHysteresisChange).toHaveBeenCalledWith(3);
    expect(onExecutionModeChange).toHaveBeenCalledWith("queued");
    expect(screen.getByLabelText("Retry delay seconds")).toBeVisible();
  });
});
