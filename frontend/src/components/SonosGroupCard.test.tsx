import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { useSonosGroupCommand } from "../queries/useSonosGroupCommand";
import { useSonosGrouping } from "../queries/useSonosGrouping";
import type { Capability, Device, SonosGroupSummary, SonosPlayerSummary } from "../types";
import SonosGroupCard from "./SonosGroupCard";

vi.mock("../queries/useSonosGroupCommand", () => ({ useSonosGroupCommand: vi.fn() }));
vi.mock("../queries/useSonosGrouping", () => ({ useSonosGrouping: vi.fn() }));
vi.mock("./DeviceCapabilityControl", () => ({ default: ({ capability }: { capability: Capability }) => <span>{capability.name}</span> }));
vi.mock("./SonosQueue", () => ({ default: ({ groupId }: { groupId: string }) => <div>Queue for {groupId}</div> }));

const group: SonosGroupSummary = { id: "group-a", name: "Lounge + Kitchen", coordinator_id: "sonos:A", member_ids: ["sonos:A", "sonos:B"] };
const players: SonosPlayerSummary[] = [{ id: "sonos:A", name: "Lounge", model: "Era 100", software_version: "1", group_id: "group-a", coordinator: true, satellites: [] }, { id: "sonos:B", name: "Kitchen", model: "One", software_version: "1", group_id: "group-a", coordinator: false, satellites: [] }];
const capability = (id: string, kind: Capability["kind"], value: Capability["value"], writable = false): Capability => ({ id, kind, name: kind, value, writable, unit: null, state_class: null, options: [], constraints: null });
const device = (address: string, capabilities: Capability[]): Device => ({ id: address, room_id: "room", name: address, available: true, metadata: { protocol: "sonos", integration: "sonos", address, manufacturer: "Sonos", model: null, last_seen: null, energy_role: null, helper: null }, capabilities });

describe("SonosGroupCard", () => {
  it("controls playback, grouping and exposes each player's rich capabilities", async () => {
    const command = vi.fn();
    const grouping = vi.fn();
    vi.mocked(useSonosGroupCommand).mockReturnValue({ mutate: command, isPending: false, isError: false } as unknown as ReturnType<typeof useSonosGroupCommand>);
    vi.mocked(useSonosGrouping).mockReturnValue({ mutate: grouping, isPending: false, isError: false } as unknown as ReturnType<typeof useSonosGrouping>);
    render(<SonosGroupCard group={group} groups={[group, { id: "group-c", name: "Office", coordinator_id: "sonos:C", member_ids: ["sonos:C"] }]} players={players} devices={[device("sonos:A", [capability("state", "media_state", "playing"), capability("title", "media_title", "Teardrop"), capability("volume", "media_volume", 32, true)]), device("sonos:B", [capability("bass", "audio_bass", 1, true)])]} />);

    expect(screen.getByText("Teardrop")).toBeInTheDocument();
    expect(screen.getByText("media_volume")).toBeInTheDocument();
    expect(screen.getByText("audio_bass")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Lounge + Kitchen pause" }));
    await userEvent.click(screen.getByRole("button", { name: "Separate Kitchen" }));
    await userEvent.click(screen.getByRole("button", { name: "Queue" }));

    expect(command).toHaveBeenCalledWith({ groupId: "group-a", command: { type: "pause" } });
    expect(grouping).toHaveBeenCalledWith({ playerId: "sonos:B", input: { type: "unjoin" } });
    expect(screen.getByText("Queue for group-a")).toBeInTheDocument();
  });
});
