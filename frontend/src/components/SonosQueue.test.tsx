import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { useAddSonosQueueItem } from "../queries/useAddSonosQueueItem";
import { useSonosGroupCommand } from "../queries/useSonosGroupCommand";
import { useSonosQueueQuery } from "../queries/useSonosQueueQuery";
import SonosQueue from "./SonosQueue";

vi.mock("../queries/useAddSonosQueueItem", () => ({ useAddSonosQueueItem: vi.fn() }));
vi.mock("../queries/useSonosGroupCommand", () => ({ useSonosGroupCommand: vi.fn() }));
vi.mock("../queries/useSonosQueueQuery", () => ({ useSonosQueueQuery: vi.fn() }));

describe("SonosQueue", () => {
  it("plays, removes and adds queue items through backend mutations", async () => {
    const command = vi.fn();
    const add = vi.fn();
    vi.mocked(useSonosGroupCommand).mockReturnValue({ mutate: command, isPending: false, isError: false } as unknown as ReturnType<typeof useSonosGroupCommand>);
    vi.mocked(useAddSonosQueueItem).mockReturnValue({ mutate: add, isPending: false, isError: false } as unknown as ReturnType<typeof useAddSonosQueueItem>);
    vi.mocked(useSonosQueueQuery).mockReturnValue({ isPending: false, isError: false, data: { server_id: "group-a", object_id: "Q:0", number_returned: 1, total_matches: 1, items: [{ id: "Q:0/1", parent_id: "Q:0", title: "Night Drive", kind: "audio", child_count: null, album_art_url: null, creator: null, artist: "Chromatics", album: null, resources: [] }] } } as unknown as ReturnType<typeof useSonosQueueQuery>);

    render(<SonosQueue groupId="group-a" />);
    await userEvent.click(screen.getByRole("button", { name: "Play Night Drive" }));
    await userEvent.click(screen.getByRole("button", { name: "Remove Night Drive" }));
    await userEvent.type(screen.getByRole("textbox", { name: "Queue item title" }), "Morning news");
    await userEvent.type(screen.getByRole("textbox", { name: "Queue media URL" }), "https://example.com/news.mp3");
    await userEvent.click(screen.getByRole("button", { name: "Add" }));

    expect(command).toHaveBeenNthCalledWith(1, { groupId: "group-a", command: { type: "play_queue", index: 0 } });
    expect(command).toHaveBeenNthCalledWith(2, { groupId: "group-a", command: { type: "remove_queue_item", index: 0 } });
    expect(add).toHaveBeenCalledWith({ groupId: "group-a", input: { uri: "https://example.com/news.mp3", title: "Morning news", position: null, as_next: false } }, expect.any(Object));
  });
});
