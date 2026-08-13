import { useDeviceCommand } from "../queries/useDeviceCommand";
import type { Capability, Device } from "../types";
import { deviceControlPolicy } from "../domain";
import CapabilityActionControl from "./CapabilityActionControl";
import CapabilityNumberControl from "./CapabilityNumberControl";
import CapabilityRangeControl from "./CapabilityRangeControl";
import CapabilitySelectControl from "./CapabilitySelectControl";
import CapabilityTextControl from "./CapabilityTextControl";
import CapabilityToggleControl from "./CapabilityToggleControl";
import {
  numericControlSpec,
  supportsInlineCapabilityControl,
} from "./capabilityControlSpec";
import MediaPlaybackControl from "./MediaPlaybackControl";

export default function DeviceCapabilityControl({
  device,
  capability,
  protectedOverride = false,
}: {
  device: Device;
  capability: Capability;
  protectedOverride?: boolean;
}) {
  const command = useDeviceCommand(protectedOverride);
  const policy = deviceControlPolicy(device);
  const send = (value: Capability["value"]) => {
    if (protectedOverride && !window.confirm(`Control protected device “${device.name}”?`)) {
      return;
    }
    command.mutate({
      deviceId: device.id,
      capabilityId: capability.id,
      value,
    });
  };
  const disabled = command.isPending || !device.available;

  if (policy === "monitor_only" || (policy === "protected" && !protectedOverride)) {
    return null;
  }
  if (!supportsInlineCapabilityControl(capability)) {
    return null;
  }

  if (capability.kind === "media_state") {
    return <MediaPlaybackControl capability={capability} deviceName={device.name} disabled={disabled} onChange={send} />;
  }

  if (capability.kind === "button_event" || capability.kind === "wake") {
    return (
      <CapabilityActionControl
        capability={capability}
        deviceName={device.name}
        disabled={disabled}
        onChange={send}
      />
    );
  }

  if (typeof capability.value === "number") {
    const spec = numericControlSpec(capability);
    return spec ? (
      <CapabilityRangeControl capability={capability} deviceName={device.name} disabled={disabled} spec={spec} onChange={send} />
    ) : (
      <CapabilityNumberControl capability={capability} deviceName={device.name} disabled={disabled} onChange={send} />
    );
  }

  if (typeof capability.value === "string" && capability.options?.length) {
    return (
      <CapabilitySelectControl capability={capability} deviceName={device.name} disabled={disabled} onChange={send} />
    );
  }

  if (typeof capability.value === "boolean") {
    return <CapabilityToggleControl capability={capability} deviceName={device.name} disabled={disabled} onChange={send} />;
  }

  return <CapabilityTextControl capability={capability} deviceName={device.name} disabled={disabled} onChange={send} />;
}
