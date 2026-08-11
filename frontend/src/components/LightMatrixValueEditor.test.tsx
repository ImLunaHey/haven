import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { LightMatrix } from "../types";
import { wrap } from "../test/componentTestHarness";
import LightMatrixValueEditor from "./LightMatrixValueEditor";

const color = { hue: 20, saturation: 80, brightness: 60, kelvin: 3_500 };
const matrix: LightMatrix = { tiles: [{ index: 0, width: 2, height: 2, x: 0, y: 0, colors: [color, color, color, color] }, { index: 1, width: 2, height: 2, x: 1, y: 0, colors: [color, color, color, color] }] };

it("switches panels and emits a complete typed matrix preset", async () => {
  const change = vi.fn();
  wrap(<LightMatrixValueEditor matrix={matrix} onChange={change} />);
  expect(screen.getAllByLabelText(/Panel 1 pixel/)).toHaveLength(4);
  await userEvent.click(screen.getByRole("button", { name: "Panel 2" }));
  expect(screen.getAllByLabelText(/Panel 2 pixel/)).toHaveLength(4);
  await userEvent.click(screen.getByRole("button", { name: "Spectrum" }));
  expect(change).toHaveBeenCalledWith(expect.objectContaining({ tiles: expect.arrayContaining([expect.objectContaining({ colors: expect.any(Array) })]) }));
});
