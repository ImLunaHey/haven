import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { usePlaySonosFavorite } from "../queries/usePlaySonosFavorite";
import SonosFavorites from "./SonosFavorites";

vi.mock("../queries/usePlaySonosFavorite", () => ({ usePlaySonosFavorite: vi.fn() }));

describe("SonosFavorites", () => {
  it("plays a favourite in the explicitly selected group", async () => {
    const mutate = vi.fn();
    vi.mocked(usePlaySonosFavorite).mockReturnValue({ mutate, isPending: false, isError: false } as unknown as ReturnType<typeof usePlaySonosFavorite>);
    render(<SonosFavorites favorites={[{ id: "FV:2/1", title: "Morning mix", subtitle: "Apple Music", has_artwork: false }]} groups={[{ id: "group-a", name: "Lounge", coordinator_id: "sonos:A", member_ids: ["sonos:A"] }]} selectedGroupId="group-a" onGroupChange={vi.fn()} />);
    await userEvent.click(screen.getByRole("button", { name: "Play Morning mix" }));
    expect(mutate).toHaveBeenCalledWith({ favoriteId: "FV:2/1", groupId: "group-a" });
  });
});
