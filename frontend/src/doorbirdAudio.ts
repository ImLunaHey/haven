const TARGET_RATE = 8_000;

export function encodeDoorBirdMuLaw(samples: Float32Array, sourceRate: number): Uint8Array {
  if (!Number.isFinite(sourceRate) || sourceRate < TARGET_RATE) throw new Error("Microphone sample rate is not supported");
  const ratio = sourceRate / TARGET_RATE;
  const length = Math.min(80_000, Math.floor(samples.length / ratio));
  const output = new Uint8Array(length);
  for (let index = 0; index < length; index += 1) {
    const start = Math.floor(index * ratio);
    const end = Math.max(start + 1, Math.floor((index + 1) * ratio));
    let total = 0;
    for (let source = start; source < Math.min(end, samples.length); source += 1) total += samples[source];
    const average = total / Math.max(1, Math.min(end, samples.length) - start);
    output[index] = linearToMuLaw(Math.round(Math.max(-1, Math.min(1, average)) * 32_767));
  }
  return output;
}

function linearToMuLaw(input: number): number {
  const bias = 0x84;
  const clip = 32_635;
  let sample = input;
  const sign = sample < 0 ? 0x80 : 0;
  if (sample < 0) sample = -sample;
  sample = Math.min(clip, sample) + bias;
  let exponent = 7;
  for (let mask = 0x4000; exponent > 0 && (sample & mask) === 0; mask >>= 1) exponent -= 1;
  const mantissa = (sample >> (exponent + 3)) & 0x0f;
  return (~(sign | (exponent << 4) | mantissa)) & 0xff;
}
