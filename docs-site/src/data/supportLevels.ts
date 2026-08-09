import type { SupportLevel } from "./types";

export const supportLevelOrder: SupportLevel[] = [
  "supported",
  "partial",
  "protocol",
  "unsupported",
  "not-applicable",
];

export const supportLevelLabels: Record<SupportLevel, string> = {
  supported: "Supported",
  partial: "Partial",
  protocol: "Protocol path",
  unsupported: "Not supported",
  "not-applicable": "Not applicable",
};

export const supportLevelDescriptions: Record<SupportLevel, string> = {
  supported: "Implemented and verified at the integration or core-feature boundary described.",
  partial: "Useful native behavior works, with a named gap that prevents a complete claim.",
  protocol:
    "The device may work through a standard transport such as MQTT, BTHome, Zigbee or Z-Wave; the named vendor integration is not implemented.",
  unsupported: "No verified Haven implementation exists today.",
  "not-applicable": "This is specific to Home Assistant's packaging or architecture and has no Haven equivalent.",
};
