import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Capability } from "../types";
import MediaPlaybackControl from "./MediaPlaybackControl";

const capability = { id: "cap", kind: "media_state", name: "Playback", writable: true, unit: null, value: "play", state_class: null, options: ["play", "pause", "stop", "previous", "next"] } as Capability;

describe("MediaPlaybackControl", () => {
  afterEach(cleanup);

  it("offers tactile transport actions and toggles playing state to pause", async () => {
    const onChange = vi.fn();
    render(<MediaPlaybackControl capability={capability} deviceName="Lounge TV" disabled={false} onChange={onChange} />);
    await userEvent.click(screen.getByRole("button", { name: "Lounge TV pause" }));
    await userEvent.click(screen.getByRole("button", { name: "Lounge TV next" }));
    expect(onChange).toHaveBeenNthCalledWith(1, "pause");
    expect(onChange).toHaveBeenNthCalledWith(2, "next");
  });

  it("disables every transport action when the renderer is unavailable", () => {
    render(<MediaPlaybackControl capability={{ ...capability, value: "stop" }} deviceName="Bedroom TV" disabled onChange={vi.fn()} />);
    expect(screen.getAllByRole("button")).toHaveLength(4);
    expect(screen.getAllByRole("button").every((button) => button.hasAttribute("disabled"))).toBe(true);
  });

  it("disables actions the renderer does not advertise", () => {
    render(<MediaPlaybackControl capability={{ ...capability, options: ["play", "pause", "stop"] }} deviceName="Cast speaker" disabled={false} onChange={vi.fn()} />);
    expect(screen.getByRole("button", { name: "Cast speaker previous" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Cast speaker next" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Cast speaker pause" })).toBeEnabled();
  });
});
