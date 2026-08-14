import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import AutomationActionsFields from "./AutomationActionsFields";
import type { AutomationActionDraft } from "./automationEditorModel";

afterEach(cleanup);

function action(overrides: Partial<AutomationActionDraft> = {}): AutomationActionDraft {
  return {
    draftId: 0,
    type: "create_notification",
    capabilityId: "",
    message: "The house needs attention",
    notificationTitle: "Security alert",
    notificationPriority: "high",
    sceneId: "",
    restoreKey: "",
    mediaDevice: "",
    mediaCommand: "pause",
    speechDeviceId: "",
    speechLanguage: "en-gb",
    speechSlow: false,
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
        speechDevices={[]}
        speechLanguages={["en-gb"]}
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
        speechDevices={[]}
        speechLanguages={["en-gb"]}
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

  it("edits rich notification fields", () => {
    const onUpdate = vi.fn();
    render(
      <AutomationActionsFields
        actions={[action()]}
        controls={[]}
        numericSensors={[]}
        scenes={[]}
        mediaSessions={[]}
        speechDevices={[]}
        speechLanguages={["en-gb"]}
        onAdd={vi.fn()}
        onRemove={vi.fn()}
        onUpdate={onUpdate}
      />,
    );
    fireEvent.change(screen.getByLabelText("Action 1 notification title"), { target: { value: "Leak detected" } });
    fireEvent.change(screen.getByLabelText("Action 1 notification priority"), { target: { value: "critical" } });
    expect(onUpdate).toHaveBeenCalledWith(0, { notificationTitle: "Leak detected" });
    expect(onUpdate).toHaveBeenCalledWith(0, { notificationPriority: "critical" });
  });

  it("edits a spoken announcement with an explicit renderer and language", () => {
    const onUpdate = vi.fn();
    render(
      <AutomationActionsFields
        actions={[action({ type: "speak_announcement", speechDeviceId: "speaker" })]}
        controls={[]}
        numericSensors={[]}
        scenes={[]}
        mediaSessions={[]}
        speechDevices={[{ id: "speaker", name: "Kitchen speaker", roomName: "Kitchen" }]}
        speechLanguages={["en-gb", "fr-ca"]}
        onAdd={vi.fn()}
        onRemove={vi.fn()}
        onUpdate={onUpdate}
      />,
    );

    expect(screen.getByRole("option", { name: "Kitchen · Kitchen speaker" })).toBeInTheDocument();
    fireEvent.change(screen.getByLabelText("Action 1 speech language"), { target: { value: "fr-ca" } });
    fireEvent.click(screen.getByLabelText("Speak slowly"));
    expect(onUpdate).toHaveBeenCalledWith(0, { speechLanguage: "fr-ca" });
    expect(onUpdate).toHaveBeenCalledWith(0, { speechSlow: true });
  });
});
