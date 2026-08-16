import { Radio } from "lucide-react";
import { useManager } from "@lucid-softworks/dialog-manager";
import { useNativeDiscoveryQuery } from "../queries/useNativeDiscoveryQuery";
import type { Room } from "../types";
import NativeDiscoveryDevice from "./NativeDiscoveryDevice";
import NativeDiscoveryModal from "./NativeDiscoveryModal";
import DeviceAutomationSuggestionsModal from "./DeviceAutomationSuggestionsModal";
import DeviceAcceptanceModal from "./DeviceAcceptanceModal";
import { openHavenDialog } from "../dialogs";

export default function NativeDiscovery({ rooms }: { rooms: Room[] }) {
  const { data: devices = [], isLoading } = useNativeDiscoveryQuery();
  const dialogs = useManager();
  const targetRooms = rooms.filter((room) => room.name !== "Outside");
  const openAutomation = (deviceId: string, deviceName: string) => {
    openHavenDialog(dialogs, {
      id: `device-automations-${deviceId}`,
      ariaLabel: `Automate ${deviceName}`,
      render: (close) => <DeviceAutomationSuggestionsModal deviceId={deviceId} deviceName={deviceName} onClose={close} />,
    });
  };
  const openAcceptance = (device: Parameters<typeof DeviceAcceptanceModal>[0]["device"]) => {
    const room = targetRooms.find((candidate) => candidate.id === device.room_id);
    if (!room) return;
    openHavenDialog(dialogs, {
      id: `device-acceptance-${device.id}`,
      ariaLabel: `${device.name} acceptance checks`,
      size: "lg",
      render: (close) => <DeviceAcceptanceModal device={device} room={room} onClose={close} onAutomate={() => { close(); openAutomation(device.id, device.name); }} />,
    });
  };
  const openReview = (device: Parameters<typeof NativeDiscoveryModal>[0]["device"]) => {
    openHavenDialog(dialogs, {
      id: `native-device-${device.address}`,
      ariaLabel: `Add ${device.name}`,
      render: (close) => <NativeDiscoveryModal device={device} rooms={targetRooms} onClose={close} onClaimed={(claimed) => { close(); openAcceptance(claimed); }} />,
    });
  };
  return (
    <div className="overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)]">
      <div className="grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 border-b border-[var(--separator)] p-4">
        <span className="grid size-9 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]">
          <Radio className="size-4" />
        </span>
        <div className="min-w-0">
          <b className="block text-xs">Native device discovery</b>
          <small className="mt-0.5 block text-[10px] text-[var(--text-muted)]">Native adapters and connected providers</small>
        </div>
        <span className="rounded-full bg-[var(--surface-muted)] px-2.5 py-1 text-[9px] text-[var(--text-muted)]">{devices.length} unassigned</span>
      </div>
      {devices.length ? (
        <div>
          {devices.map((device) => (
            <NativeDiscoveryDevice
              key={device.address}
              device={device}
              onReview={() => openReview(device)}
            />
          ))}
        </div>
      ) : (
        <p className="m-0 px-4 py-8 text-center text-[11px] text-[var(--text-muted)]">
          {isLoading
            ? "Checking nearby adapters…"
            : "No unassigned devices found. Pair a local device or connect a provider account to discover more."}
        </p>
      )}
    </div>
  );
}
