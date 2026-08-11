import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { useDeleteSonosAlarm } from "../queries/useDeleteSonosAlarm";
import { useSetSonosAlarmEnabled } from "../queries/useSetSonosAlarmEnabled";
import SonosAlarms from "./SonosAlarms";

vi.mock("../queries/useDeleteSonosAlarm", () => ({ useDeleteSonosAlarm: vi.fn() }));
vi.mock("../queries/useSetSonosAlarmEnabled", () => ({ useSetSonosAlarmEnabled: vi.fn() }));
vi.mock("./SonosAlarmEditor", () => ({ default: () => <div>Alarm editor</div> }));

describe("SonosAlarms", () => {
  it("toggles, edits and deletes a player alarm", async () => {
    const toggle = vi.fn();
    const remove = vi.fn();
    vi.mocked(useSetSonosAlarmEnabled).mockReturnValue({ mutate: toggle, isPending: false, isError: false } as unknown as ReturnType<typeof useSetSonosAlarmEnabled>);
    vi.mocked(useDeleteSonosAlarm).mockReturnValue({ mutate: remove, isPending: false, isError: false } as unknown as ReturnType<typeof useDeleteSonosAlarm>);
    render(<SonosAlarms alarms={[{ id: 4, start_time: "06:30:00", duration: null, recurrence: "WEEKDAYS", enabled: true, player_id: "sonos:A", source_title: "Wake up", favorite_id: "FV:1", play_mode: "normal", volume: 20, include_linked_zones: false }]} favorites={[]} players={[{ id: "sonos:A", name: "Bedroom", model: null, software_version: null, group_id: "g", coordinator: true, satellites: [] }]} />);

    await userEvent.click(screen.getByRole("switch", { name: "Disable Bedroom alarm" }));
    await userEvent.click(screen.getByRole("button", { name: "Edit Bedroom alarm" }));
    await userEvent.click(screen.getByRole("button", { name: "Delete Bedroom alarm" }));

    expect(toggle).toHaveBeenCalledWith({ id: 4, enabled: false });
    expect(remove).toHaveBeenCalledWith(4);
    expect(screen.getByText("Alarm editor")).toBeInTheDocument();
  });
});
