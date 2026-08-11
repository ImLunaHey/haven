import { expect, it } from "vitest";
import type { Capability } from "../types";
import { numericControlSpec } from "./capabilityControlSpec";

it("treats infrared brightness as a bounded percentage", () => {
  const capability: Capability = {
    id: "infrared",
    name: "Night vision",
    kind: "infrared_brightness",
    writable: true,
    unit: "%",
    value: 50,
    state_class: null,
    options: [],
    constraints: null,
  };
  expect(numericControlSpec(capability)).toEqual({ min: 0, max: 100, step: 1 });
});
