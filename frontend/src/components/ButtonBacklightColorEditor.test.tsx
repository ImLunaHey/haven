import { fireEvent, screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import type { LightColor } from "../types";
import { wrap } from "../test/componentTestHarness";
import ButtonBacklightColorEditor from "./ButtonBacklightColorEditor";

const color: LightColor = { hue: 220, saturation: 70, brightness: 40, kelvin: 3500 };

it("edits every user-facing HSBK channel as one typed colour", () => {
  const change = vi.fn();
  wrap(<ButtonBacklightColorEditor label="On" color={color} onChange={change} />);
  fireEvent.change(screen.getByLabelText("On brightness"), { target: { value: "72" } });
  expect(change).toHaveBeenLastCalledWith({ ...color, brightness: 72 });
  fireEvent.change(screen.getByLabelText("On colour temperature"), { target: { value: "4200" } });
  expect(change).toHaveBeenLastCalledWith({ ...color, kelvin: 4200 });
  fireEvent.change(screen.getByLabelText("On colour"), { target: { value: "#ff0000" } });
  expect(change).toHaveBeenLastCalledWith(expect.objectContaining({ hue: 0, saturation: 100 }));
});
