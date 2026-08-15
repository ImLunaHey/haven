import { expect, test } from "vitest";
import { encodeDoorBirdMuLaw } from "./doorbirdAudio";

test("encodes browser PCM as bounded 8 kHz G.711 mu-law", () => {
  const silence = encodeDoorBirdMuLaw(new Float32Array(48_000), 48_000);
  expect(silence).toHaveLength(8_000);
  expect([...silence].every((value) => value === 0xff)).toBe(true);
  const long = encodeDoorBirdMuLaw(new Float32Array(48_000 * 12), 48_000);
  expect(long).toHaveLength(80_000);
});
