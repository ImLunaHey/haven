import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { DlnaObject } from "../types";
import DlnaObjectCard from "./DlnaObjectCard";

const item = { id: "movie", parent_id: "0", title: "Arrival", kind: "video", child_count: null, album_art_url: null, creator: null, artist: null, album: null, resources: [{ url: "http://media/movie.mp4", protocol_info: null, mime_type: "video/mp4", duration_seconds: 120, size_bytes: 1000 }] } as DlnaObject;

describe("DlnaObjectCard", () => {
  afterEach(cleanup);
  it("starts a playable network item on the selected renderer", async () => {
    const play = vi.fn();
    render(<DlnaObjectCard item={item} canPlay playing={false} onOpen={vi.fn()} onPlay={play} />);
    expect(screen.getByRole("heading", { name: "Arrival" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Play on renderer" }));
    expect(play).toHaveBeenCalledOnce();
  });

  it("summarises multi-format resources and exposes negotiation progress", () => {
    render(<DlnaObjectCard item={{ ...item, resources: [...item.resources, { ...item.resources[0], url: "http://media/movie.webm", mime_type: "video/webm" }] }} canPlay playing onOpen={vi.fn()} onPlay={vi.fn()} />);
    expect(screen.getByText(/2 compatible formats/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Negotiating…" })).toBeDisabled();
  });
});
