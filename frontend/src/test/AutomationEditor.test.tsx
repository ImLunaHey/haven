import "./componentTestHarness";
import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import AutomationEditor from "../components/AutomationEditor";
import { api } from "../api";
import { data, protectCamera, wrap } from "./componentTestHarness";

describe("automation editor", () => {
  it("builds typed automation actions", async () => {
    const close = vi.fn();
    wrap(<AutomationEditor data={data} onClose={close} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 type" }),
      "create_notification",
    );
    await userEvent.clear(screen.getByRole("textbox", { name: "Action 1 message" }));
    await userEvent.type(
      screen.getByRole("textbox", { name: "Action 1 message" }),
      "Open the windows",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: expect.objectContaining({ type: "numeric_above" }),
          actions: [
            { type: "create_notification", title: null, message: "Open the windows", priority: null },
          ],
        }),
      ),
    );
    expect(close).toHaveBeenCalled();
  });
  it("builds strict automation reliability policies", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.clear(screen.getByLabelText("Trigger confirmation seconds"));
    await userEvent.type(screen.getByLabelText("Trigger confirmation seconds"), "120");
    await userEvent.clear(screen.getByLabelText("Trigger hysteresis"));
    await userEvent.type(screen.getByLabelText("Trigger hysteresis"), "1.5");
    await userEvent.selectOptions(screen.getByLabelText("Execution mode"), "restart");
    await userEvent.clear(screen.getByLabelText("Maximum runtime seconds"));
    await userEvent.type(screen.getByLabelText("Maximum runtime seconds"), "900");
    await userEvent.selectOptions(screen.getByLabelText("Retry attempts"), "2");
    await userEvent.clear(screen.getByLabelText("Retry delay seconds"));
    await userEvent.type(screen.getByLabelText("Retry delay seconds"), "15");
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          policy: {
            for_seconds: 120,
            hysteresis: 1.5,
            execution_mode: "restart",
            max_runtime_seconds: 900,
            retry_attempts: 2,
            retry_delay_seconds: 15,
          },
        }),
      ),
    );
  });
  it("builds durable wait-until actions", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 type" }),
      "wait_until",
    );
    await userEvent.selectOptions(
      screen.getByLabelText("Action 1 condition capability"),
      "outside-temperature",
    );
    await userEvent.selectOptions(
      screen.getByLabelText("Action 1 condition operator"),
      "less_than",
    );
    await userEvent.clear(screen.getByLabelText("Action 1 condition value"));
    await userEvent.type(screen.getByLabelText("Action 1 condition value"), "18");
    await userEvent.clear(screen.getByLabelText("Action 1 timeout"));
    await userEvent.type(screen.getByLabelText("Action 1 timeout"), "600");
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          actions: [{
            type: "wait_until",
            condition: {
              type: "comparison",
              capability_id: "outside-temperature",
              operator: "less_than",
              value: 18,
            },
            timeout_seconds: 600,
          }],
        }),
      ),
    );
  });
  it("builds conditional scene branches", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 type" }),
      "choose",
    );
    await userEvent.selectOptions(
      screen.getByLabelText("Action 1 condition capability"),
      "temperature",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          actions: [{
            type: "choose",
            condition: {
              type: "comparison",
              capability_id: "temperature",
              operator: "greater_than",
              value: 20,
            },
            then_actions: [{ type: "activate_scene", scene_id: "scene" }],
            else_actions: [],
          }],
        }),
      ),
    );
  });
  it("builds repeated device-event automation triggers", async () => {
    const close = vi.fn();
    wrap(<AutomationEditor data={data} onClose={close} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger type" }),
      "event_received",
    );
    await userEvent.type(screen.getByLabelText("Event value"), "press");
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: {
            type: "event_received",
            capability_id: "doorbell-event",
            value: "press",
          },
        }),
      ),
    );
  });
  it("builds live capability comparison conditions", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Condition type" }),
      "capability_comparison",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Left comparison capability" }),
      "outside-temperature",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Condition operator" }),
      "less_than",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Right comparison capability" }),
      "temperature",
    );
    await userEvent.clear(screen.getByRole("spinbutton", { name: "Comparison margin" }));
    await userEvent.type(
      screen.getByRole("spinbutton", { name: "Comparison margin" }),
      "2",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          conditions: [
            {
              type: "capability_comparison",
              left_capability_id: "outside-temperature",
              operator: "less_than",
              right_capability_id: "temperature",
              margin: 2,
            },
          ],
        }),
      ),
    );
  });
  it("builds household-mode automation triggers", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger type" }),
      "household_mode_changed",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger household mode" }),
      "night",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: { type: "household_mode_changed", mode: "night" },
        }),
      ),
    );
  });
  it("builds camera detection automation triggers", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger type" }),
      "camera_event",
    );
    await screen.findByText("Balcony camera");
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger camera" }),
      protectCamera.id,
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Camera detection" }),
      "person",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: {
            type: "camera_event",
            camera_id: protectCamera.id,
            kind: "smart_detection",
            detection: "person",
          },
        }),
      ),
    );
  });
  it("builds Jellyfin playback automation triggers", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger type" }),
      "media_playback",
    );
    await screen.findByText("Apple TV");
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Media player" }),
      "Apple TV",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Playback state" }),
      "playing",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: {
            type: "media_playback",
            device_name: "Apple TV",
            state: "playing",
          },
        }),
      ),
    );
  });
  it("builds camera-driven media control actions", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Trigger type" }),
      "camera_event",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 type" }),
      "control_media",
    );
    await screen.findByRole("option", { name: "Apple TV" });
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 media player" }),
      "Apple TV",
    );
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 media command" }),
      "pause",
    );
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          trigger: expect.objectContaining({ type: "camera_event" }),
          actions: [{ type: "control_media", device_name: "Apple TV", command: "pause" }],
        }),
      ),
    );
  });
  it("builds sunset-aware media scenes with a restore point", async () => {
    wrap(<AutomationEditor data={data} onClose={vi.fn()} />);
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Condition type" }),
      "sun_below_horizon",
    );
    await userEvent.clear(screen.getByRole("spinbutton", { name: "Sunset offset" }));
    await userEvent.type(screen.getByRole("spinbutton", { name: "Sunset offset" }), "15");
    await userEvent.selectOptions(
      screen.getByRole("combobox", { name: "Action 1 type" }),
      "activate_scene_with_restore",
    );
    await userEvent.clear(screen.getByRole("textbox", { name: "Action 1 restore key" }));
    await userEvent.type(screen.getByRole("textbox", { name: "Action 1 restore key" }), "media_lounge");
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));
    await waitFor(() =>
      expect(api.createAutomation).toHaveBeenCalledWith(
        expect.objectContaining({
          conditions: [{ type: "sun_below_horizon", offset_minutes: 15 }],
          actions: [{ type: "activate_scene_with_restore", scene_id: "scene", restore_key: "media_lounge" }],
        }),
      ),
    );
  });
});
