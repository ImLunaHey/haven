import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { useCreateSonosAlarm } from "../queries/useCreateSonosAlarm";
import { useUpdateSonosAlarm } from "../queries/useUpdateSonosAlarm";
import SonosAlarmEditor from "./SonosAlarmEditor";

vi.mock("../queries/useCreateSonosAlarm", () => ({ useCreateSonosAlarm: vi.fn() }));
vi.mock("../queries/useUpdateSonosAlarm", () => ({ useUpdateSonosAlarm: vi.fn() }));

describe("SonosAlarmEditor", () => {
  it("creates a typed alarm from natural controls", async () => {
    const create = vi.fn();
    vi.mocked(useCreateSonosAlarm).mockReturnValue({ mutate: create, isPending: false, isError: false } as unknown as ReturnType<typeof useCreateSonosAlarm>);
    vi.mocked(useUpdateSonosAlarm).mockReturnValue({ mutate: vi.fn(), isPending: false, isError: false } as unknown as ReturnType<typeof useUpdateSonosAlarm>);
    render(<SonosAlarmEditor players={[{ id: "sonos:A", name: "Bedroom", model: null, software_version: null, group_id: "g", coordinator: true, satellites: [] }]} favorites={[{ id: "FV:1", title: "Wake up", subtitle: null, has_artwork: false }]} onClose={vi.fn()} />);

    await userEvent.selectOptions(screen.getByRole("combobox", { name: "Alarm sound" }), "FV:1");
    await userEvent.click(screen.getByRole("button", { name: "Create alarm" }));

    expect(create).toHaveBeenCalledWith(expect.objectContaining({ player_id: "sonos:A", source: { type: "favorite", favorite_id: "FV:1" }, start_time: "07:00:00", recurrence: "WEEKDAYS" }), expect.any(Object));
  });
});
