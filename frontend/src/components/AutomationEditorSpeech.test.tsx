import "../test/componentTestHarness";
import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { api } from "../api";
import type { Device } from "../types";
import { data, wrap } from "../test/componentTestHarness";
import AutomationEditor from "./AutomationEditor";

const speaker = {
  id: "kitchen-speaker",
  room_id: data.home.rooms[0].id,
  name: "Kitchen speaker",
  available: true,
  metadata: { protocol: "google_cast", integration: "google_cast" },
  capabilities: [
    { id: "speech-source", kind: "media_source", name: "Source", writable: true, unit: null, value: "", state_class: null, options: [] },
    { id: "speech-state", kind: "media_state", name: "Playback", writable: true, unit: null, value: "stop", state_class: null, options: ["play", "pause", "stop"] },
  ],
} as Device;

describe("AutomationEditor spoken announcements", () => {
  it("creates a typed unattended speech action", async () => {
    const speechData = {
      ...data,
      home: {
        ...data.home,
        rooms: data.home.rooms.map((room, index) => index === 0
          ? { ...room, devices: [...room.devices, speaker] }
          : room),
      },
    };
    wrap(<AutomationEditor data={speechData} onClose={vi.fn()} />);

    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Action 1 type" }), "speak_announcement");
    await userEvent.clear(screen.getByRole("textbox", { name: "Action 1 message" }));
    await userEvent.type(screen.getByRole("textbox", { name: "Action 1 message" }), "The washing machine is finished.");
    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Action 1 speech language" }), "fr-ca");
    await userEvent.click(screen.getByLabelText("Speak slowly"));
    await userEvent.click(screen.getByRole("button", { name: "Save automation" }));

    await waitFor(() => expect(api.createAutomation).toHaveBeenCalledWith(expect.objectContaining({
      actions: [{
        type: "speak_announcement",
        device_id: "kitchen-speaker",
        message: "The washing machine is finished.",
        language: "fr-ca",
        slow: true,
      }],
    })));
  });
});
