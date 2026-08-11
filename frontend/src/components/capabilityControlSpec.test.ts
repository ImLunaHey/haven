import { expect, it } from "vitest";
import type { Capability } from "../types";
import { numericControlSpec, supportsInlineCapabilityControl } from "./capabilityControlSpec";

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

it("uses the native Sonos tone range for bass and treble", () => {
  const capability: Capability = {
    id: "bass",
    name: "Bass",
    kind: "audio_bass",
    writable: true,
    unit: null,
    value: 0,
    state_class: null,
    options: [],
    constraints: null,
  };

  expect(numericControlSpec(capability)).toEqual({ min: -10, max: 10, step: 1 });
});

it("keeps sensor displays out of primary inline power controls", () => {
  const display: Capability = {
    id: "display",
    name: "Display",
    kind: "switch",
    writable: true,
    unit: null,
    value: true,
    state_class: null,
    options: [],
    constraints: null,
  };

  expect(supportsInlineCapabilityControl(display)).toBe(false);
});
