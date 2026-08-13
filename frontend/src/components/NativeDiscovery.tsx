import { Radio } from "lucide-react";
import { useState } from "react";
import { useNativeDiscoveryQuery } from "../queries/useNativeDiscoveryQuery";
import { useClaimDiscoveredDevice } from "../queries/useClaimDiscoveredDevice";
import type { Room } from "../types";
import NativeDiscoveryDevice from "./NativeDiscoveryDevice";
import NativeDiscoveryModal from "./NativeDiscoveryModal";
import DeviceAutomationSuggestionsModal from "./DeviceAutomationSuggestionsModal";
import type { Device } from "../types";
import DeviceAcceptanceModal from "./DeviceAcceptanceModal";

export default function NativeDiscovery({ rooms }: { rooms: Room[] }) {
  const { data: devices = [], isLoading } = useNativeDiscoveryQuery();
  const claim = useClaimDiscoveredDevice();
  const [selectedAddress, setSelectedAddress] = useState<string | null>(null);
  const [acceptanceDevice, setAcceptanceDevice] = useState<Device | null>(null);
  const [automationDevice, setAutomationDevice] = useState<Device | null>(null);
  const targetRooms = rooms.filter((room) => room.name !== "Outside");
  const selectedDevice = devices.find((device) => device.address === selectedAddress);
  const acceptanceRoom = targetRooms.find((room) => room.id === acceptanceDevice?.room_id);
  return (
    <div className="overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)]">
      <div className="grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 border-b border-[var(--separator)] p-4">
        <span className="grid size-9 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]">
          <Radio className="size-4" />
        </span>
        <div className="min-w-0">
          <b className="block text-xs">Native device discovery</b>
          <small className="mt-0.5 block text-[10px] text-[var(--text-muted)]">Direct adapters · no bridge required</small>
        </div>
        <span className="rounded-full bg-[var(--surface-muted)] px-2.5 py-1 text-[9px] text-[var(--text-muted)]">{devices.length} nearby</span>
      </div>
      {devices.length ? (
        <div>
          {devices.map((device) => (
            <NativeDiscoveryDevice
              key={device.address}
              device={device}
              onReview={() => setSelectedAddress(device.address)}
            />
          ))}
        </div>
      ) : (
        <p className="m-0 px-4 py-8 text-center text-[11px] text-[var(--text-muted)]">
          {isLoading
            ? "Checking nearby adapters…"
            : "No unassigned devices nearby. Open Zigbee pairing above or enable Bluetooth discovery in haven.toml."}
        </p>
      )}
      {selectedDevice && <NativeDiscoveryModal device={selectedDevice} rooms={targetRooms} pending={claim.isPending} error={claim.isError} onClose={() => setSelectedAddress(null)} onClaim={(input) => claim.mutate(input, { onSuccess: (device) => { setSelectedAddress(null); if (device.room_id) setAcceptanceDevice(device); } })} />}
      {acceptanceDevice && acceptanceRoom && <DeviceAcceptanceModal device={acceptanceDevice} room={acceptanceRoom} onClose={() => setAcceptanceDevice(null)} onAutomate={() => { setAutomationDevice(acceptanceDevice); setAcceptanceDevice(null); }} />}
      {automationDevice && <DeviceAutomationSuggestionsModal deviceId={automationDevice.id} deviceName={automationDevice.name} onClose={() => setAutomationDevice(null)} />}
    </div>
  );
}
