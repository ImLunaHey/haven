import type { Capability, Device, Home, Room } from "./types";
export const capability = (device: Device, kind: string) =>
  device.capabilities.find((c) => c.kind === kind);
export const roomCapability = (room: Room, kind: string) =>
  room.devices.flatMap((d) => d.capabilities).find((c) => c.kind === kind);
export const numericValue = (item?: Capability) =>
  typeof item?.value === "number" ? item.value : 0;
export const displayValue = (item?: Capability) =>
  item
    ? `${typeof item.value === "number" ? item.value.toFixed(1) : item.value}${item.unit ?? ""}`
    : "—";
export const countActiveLights = (home: Home) =>
  home.rooms
    .flatMap((r) => r.devices)
    .filter(
      (d) =>
        d.name.includes("Light") && capability(d, "switch")?.value === true,
    ).length;
