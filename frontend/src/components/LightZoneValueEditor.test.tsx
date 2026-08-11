import { fireEvent, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { LightColor } from "../types";
import { wrap } from "../test/componentTestHarness";
import LightZoneValueEditor from "./LightZoneValueEditor";

const colors: LightColor[] = [
  { hue: 0, saturation: 100, brightness: 100, kelvin: 3_500 },
  { hue: 120, saturation: 100, brightness: 100, kelvin: 3_500 },
];

it("edits one zone without changing the other zone", async () => {
  const change = vi.fn();
  wrap(<LightZoneValueEditor colors={colors} onChange={change} />);
  await userEvent.click(screen.getByRole("button", { name: "Calm" }));
  expect(change).toHaveBeenCalledWith(expect.arrayContaining([expect.objectContaining({ saturation: 55 })]));
  fireEvent.change(screen.getByLabelText("Zone 1"), { target: { value: "#0000ff" } });
  expect(change).toHaveBeenLastCalledWith([expect.objectContaining({ hue: 240 }), colors[1]]);
});
