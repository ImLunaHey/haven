import type { SupportLevel } from "./types";

export const supportLevelOrder: SupportLevel[] = [
  "supported",
  "partial",
  "recipe",
  "protocol",
  "unsupported",
];

export const supportLevelLabels: Record<SupportLevel, string> = {
  supported: "Supported",
  partial: "Partial",
  recipe: "Recipe-ready",
  protocol: "Protocol path",
  unsupported: "Not supported",
};

export const supportLevelDescriptions: Record<SupportLevel, string> = {
  supported: "Implemented and verified at the integration or core-feature boundary described.",
  partial: "Useful native behavior works, with a named gap that prevents a complete claim.",
  recipe:
    "Haven can connect it to the typed event pipeline through a configurable HTTP recipe, but the provider-specific API, discovery, commands and verification are not complete.",
  protocol:
    "The device may work through a standard transport such as MQTT, BTHome, Zigbee or Z-Wave; the named vendor integration is not implemented.",
  unsupported: "No verified Haven implementation exists today.",
};
