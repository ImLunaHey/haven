import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { LightingEffect } from "../types";
import { wrap } from "../test/componentTestHarness";
import LightingEffectValueEditor from "./LightingEffectValueEditor";

const effect: LightingEffect = { mode: "off", speed_ms: 4_000, remaining_seconds: 0, direction: null, palette: [] };

it("builds typed move and palette effects without raw protocol fields", async () => {
  const change = vi.fn();
  const view = wrap(<LightingEffectValueEditor effect={effect} options={["off", "move", "morph"]} onChange={change} />);
  await userEvent.click(screen.getByRole("button", { name: "Move" }));
  expect(change).toHaveBeenLastCalledWith(expect.objectContaining({ mode: "move", direction: "forward", palette: [] }));

  view.rerender(<LightingEffectValueEditor effect={effect} options={["off", "move", "morph"]} onChange={change} />);
  await userEvent.click(screen.getByRole("button", { name: "Morph" }));
  expect(change).toHaveBeenLastCalledWith(expect.objectContaining({ mode: "morph", direction: null, palette: expect.any(Array) }));
  expect(change.mock.calls.at(-1)?.[0].palette).toHaveLength(4);
});

