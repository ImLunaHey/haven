import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import AutomationActionsFields from "./AutomationActionsFields";
import type { AutomationActionDraft } from "./automationEditorModel";

afterEach(cleanup);

function action(overrides: Partial<AutomationActionDraft> = {}): AutomationActionDraft {
  return {
    type: "create_notification",
    capabilityId: "",
    message: "The house needs attention",
    sceneId: "",
    restoreKey: "",
    mediaDevice: "",
    mediaCommand: "pause",
    seconds: 1,
    value: true,
    conditionCapabilityId: "",
    conditionOperator: "greater_than",
    conditionValue: 1,
    timeoutSeconds: 60,
    thenSceneId: "",
    elseSceneId: "",
    ...overrides,
  };
}

describe("AutomationActionsFields", () => {
  it("adds actions", () => {
    const onAdd = vi.fn();
    render(
      <AutomationActionsFields
        actions={[]}
        controls={[]}
        numericSensors={[]}
        scenes={[]}
        mediaSessions={[]}
        onAdd={onAdd}
        onRemove={vi.fn()}
        onUpdate={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Add action" }));
    expect(onAdd).toHaveBeenCalledOnce();
  });

  it("updates and removes an action", () => {
    const onRemove = vi.fn();
    const onUpdate = vi.fn();
    render(
      <AutomationActionsFields
        actions={[action(), action({ message: "Second" })]}
        controls={[]}
        numericSensors={[]}
        scenes={[]}
        mediaSessions={[]}
        onAdd={vi.fn()}
        onRemove={onRemove}
        onUpdate={onUpdate}
      />,
    );

    fireEvent.change(screen.getByLabelText("Action 1 message"), {
      target: { value: "Updated" },
    });
    fireEvent.click(screen.getByRole("button", { name: "Remove action 2" }));

    expect(onUpdate).toHaveBeenCalledWith(0, { message: "Updated" });
    expect(onRemove).toHaveBeenCalledWith(1);
  });
});
