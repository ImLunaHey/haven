import type { KeyboardEvent } from "react";
import { useManager } from "@lucid-softworks/dialog-manager";
import { deviceIcon, formatCapabilityValue } from "../devicePresentation";
import type { Device } from "../types";
import { supportsInlineCapabilityControl } from "./capabilityControlSpec";
import AppleTvInlineControls from "./AppleTvInlineControls";
import AppleTvRemoteModal from "./AppleTvRemoteModal";
import DeviceCapabilityControl from "./DeviceCapabilityControl";
import { deviceAllowsRegularControl } from "../domain";
import { openHavenDialog } from "../dialogs";

function appleTvStatus(device: Device) {
  const power = device.capabilities.find((capability) => capability.kind === "switch" && capability.name.toLowerCase() === "power");
  if (power?.value === false) return "Off";
  const source = device.capabilities.find((capability) => capability.kind === "media_source");
  const playback = device.capabilities.find((capability) => capability.kind === "media_state");
  const title = device.capabilities.find((capability) => capability.kind === "media_title");
  const media = title?.value || source?.value;
  const playbackText = String(playback?.value ?? "").replaceAll("_", " ");
  const playbackLabel = playbackText && !["idle", "unknown"].includes(playbackText.toLowerCase())
    ? `${playbackText[0].toUpperCase()}${playbackText.slice(1)}`
    : null;
  const parts = [media, playbackLabel]
    .filter((value) => value != null && String(value).trim() && String(value).toLowerCase() !== "unknown")
    .map(String);
  return parts.length ? parts.join(" · ") : "Ready";
}

export default function DeviceRow({ device, onOpen }: { device: Device; onOpen?: () => void }) {
  const dialogs = useManager();
  const isAppleTv = device.metadata.integration === "apple_tv" || device.metadata.protocol === "apple_tv";
  const isCleaner = device.capabilities.some((capability) => ["vacuum_state", "lawn_mower_state"].includes(capability.kind));
  const controls = device.capabilities.filter(
    (capability) => deviceAllowsRegularControl(device)
      && capability.writable
      && !isCleaner
      && supportsInlineCapabilityControl(capability),
  );
  const control = controls[0];
  const rotaryChannelCount = new Set(device.capabilities
    .flatMap((capability) => {
      if (capability.kind !== "dimmer_event") return [];
      const channel = /^Channel (\d+) dial$/.exec(capability.name)?.[1];
      return channel ? [channel] : [];
    })).size;
  const battery = device.capabilities.find((capability) => capability.kind === "battery");
  const isDualButton = device.metadata.model?.toLowerCase() === "bilresa dual button";
  const buttonCount = isDualButton
    ? device.capabilities.filter((capability) => capability.kind === "button_event").length
    : 0;
  const reading = [
    "vacuum_state",
    "lawn_mower_state",
    "smoke",
    "carbon_monoxide",
    "moisture_detected",
    "gas_detected",
    "contact",
    "air_quality",
    "carbon_dioxide",
    "temperature",
    "humidity",
    "pm25",
    "illuminance",
    "battery",
  ].map((kind) => device.capabilities.find((capability) => capability.kind === kind))
    .find(Boolean)
    ?? device.capabilities.find((capability) => capability.name.toLowerCase() !== "display")
    ?? device.capabilities[0];
  const active =
    typeof control?.value === "number" ? control.value > 0 : control?.value === true;
  const illuminance = device.capabilities.find((capability) => capability.kind === "illuminance");
  const occupancy = device.capabilities.find((capability) => capability.kind === "occupancy" || capability.kind === "motion");
  const combinedSensorStatus = illuminance && occupancy && typeof occupancy.value === "boolean"
    ? `${formatCapabilityValue(illuminance)} · ${occupancy.value ? "Motion detected" : "No motion"}`
    : null;
  const defaultStatus = control
    ? control.kind === "lock"
      ? active ? "Locked" : "Unlocked"
      : typeof control.value === "number"
        ? formatCapabilityValue(control)
        : active ? "On" : "Off"
    : formatCapabilityValue(reading);
  const rotaryStatus = rotaryChannelCount
    ? `${rotaryChannelCount} automation channels${battery ? ` · ${formatCapabilityValue(battery)}` : ""}`
    : null;
  const dualButtonStatus = buttonCount
    ? `${buttonCount} automation buttons${battery ? ` · ${formatCapabilityValue(battery)}` : ""}`
    : null;
  const status = !device.available ? "Unavailable" : isAppleTv ? appleTvStatus(device) : combinedSensorStatus ?? rotaryStatus ?? dualButtonStatus ?? defaultStatus;
  const Icon = deviceIcon(device);
  const openWithKeyboard = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.target === event.currentTarget && (event.key === "Enter" || event.key === " ")) {
      event.preventDefault();
      onOpen?.();
    }
  };
  const openRemote = () => {
    openHavenDialog(dialogs, {
      id: `apple-tv-remote-${device.id}`,
      ariaLabel: `${device.name} remote`,
      size: "sm",
      render: (close) => <AppleTvRemoteModal device={device} onClose={close} />,
    });
  };
  return <>
    <div className={`flex min-h-12.5 items-center gap-2.5 border-b border-[var(--separator)] px-1 py-2 last:border-b-0 ${onOpen ? "cursor-pointer rounded-md outline-none hover:bg-[var(--surface-muted)] focus-visible:bg-[var(--accent-soft)]" : ""}`} role={onOpen ? "button" : undefined} tabIndex={onOpen ? 0 : undefined} aria-label={onOpen ? `Open ${device.name} details` : undefined} onClick={onOpen} onKeyDown={openWithKeyboard}>
      <span className="grid size-8 shrink-0 place-items-center rounded-md bg-[var(--surface-muted)] text-amber-500">
        <Icon className="size-4" />
      </span>
      <div className="flex min-w-0 flex-1 flex-col">
        <b className="truncate text-[11px]">{device.name}</b>
        <small className="text-[9px] text-[var(--text-muted)]">{status}</small>
      </div>
      {isAppleTv && controls.length > 0 ? (
        <div className="ml-auto" onClick={(event) => event.stopPropagation()} onKeyDown={(event) => event.stopPropagation()}>
          <AppleTvInlineControls device={device} onOpenRemote={openRemote} />
        </div>
      ) : controls.length > 0 && (
        <div className="device-controls [display:flex] [flex:0_1_auto] [align-items:center] [justify-content:flex-end] [gap:7px] [min-width:0] max-[620px]:[flex:1_0_100%] max-[620px]:[justify-content:stretch] max-[620px]:[padding-left:42px] ml-auto flex min-w-0 items-center gap-1.5" onClick={(event) => event.stopPropagation()} onKeyDown={(event) => event.stopPropagation()}>
          {controls.map((capability) => (
            <DeviceCapabilityControl
              key={capability.id}
              device={device}
              capability={capability}
            />
          ))}
        </div>
      )}
    </div>
  </>;
}
