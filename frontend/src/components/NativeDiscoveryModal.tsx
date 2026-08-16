import { Bluetooth, Check, Cloud, CloudCog, MapPin, Radio, Signal, X } from "lucide-react";
import { useState } from "react";
import { formatCapabilityStateValue } from "../devicePresentation";
import { useClaimDiscoveredDevice } from "../queries/useClaimDiscoveredDevice";
import type { Device, DiscoveredDevice, Room } from "../types";
import IBeaconDetails from "./IBeaconDetails";

export default function NativeDiscoveryModal({
  device,
  rooms,
  onClaimed,
  onClose,
}: {
  device: DiscoveredDevice;
  rooms: Room[];
  onClaimed: (device: Device) => void;
  onClose: () => void;
}) {
  const [name, setName] = useState(device.name);
  const [roomId, setRoomId] = useState(() => suggestedRoomId(device, rooms));
  const claim = useClaimDiscoveredDevice();
  const homeScoped = device.scope === "home";
  const providerDevice = Boolean(device.provider);
  const providerPlacement = [device.provider?.location_name, device.provider?.room_name]
    .filter(Boolean)
    .join(" · ");

  return (
      <section aria-labelledby="native-device-title">
        <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-lg">
          <span className="grid size-10 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]">{homeScoped ? <CloudCog className="size-5" /> : providerDevice ? <Cloud className="size-5" /> : <Bluetooth className="size-5" />}</span>
          <div className="min-w-0 flex-1"><h2 id="native-device-title" className="m-0 truncate text-base font-semibold">Add {device.name}</h2><p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Review what Haven found before adding it</p></div>
          <button type="button" className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} aria-label="Close"><X className="size-4" /></button>
        </header>

        <form className="p-4" onSubmit={(event) => { event.preventDefault(); claim.mutate({ address: device.address, room_id: homeScoped ? null : roomId, name: name.trim() }, { onSuccess: onClaimed }); }}>
          <div className="mb-5 flex gap-3 rounded-lg border border-emerald-500/25 bg-emerald-500/8 p-4">
            <Radio className="mt-0.5 size-4 shrink-0 text-emerald-500" />
            <div><strong className="block text-xs">{homeScoped ? "Home-wide service" : providerDevice ? "Connected account device" : "Direct local connection"}</strong><p className="m-0 mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">{homeScoped ? `This ${device.protocol} feed belongs to the whole home. Haven will keep it in Services and make its readings available to history and automations.` : providerDevice ? `This device remains linked by its stable ${device.protocol} identity and joins Haven’s normal device, history, and automation pipeline.` : `This device connects through Haven’s native ${device.protocol} adapter and joins the normal device, history, and automation pipeline.`}</p></div>
          </div>

          {device.provider && <div className="mb-5 flex gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><MapPin className="mt-0.5 size-4 shrink-0 text-[var(--accent)]" /><div><strong className="block text-xs">Provider placement</strong><p className="m-0 mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">{providerPlacement || "The account did not report a named location or room."} Haven uses a matching room only as a suggestion and will not move an added device when the provider placement changes.</p></div></div>}

          <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1">
            <label htmlFor="native-device-name" className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Device name<input id="native-device-name" required maxLength={80} value={name} onChange={(event) => setName(event.target.value)} className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" /></label>
            {homeScoped ? <div className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Location<div className="flex min-h-10 items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)]">Services · whole home</div></div> : <label htmlFor="native-device-room" className="grid gap-1.5 text-[10px] font-medium text-[var(--text-muted)]">Room<select id="native-device-room" required value={roomId} onChange={(event) => setRoomId(event.target.value)} className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]"><option value="" disabled>Choose a room</option>{rooms.map((room) => <option key={room.id} value={room.id}>{room.name}</option>)}</select></label>}
          </div>

          {device.protocol === "ibeacon" && <IBeaconDetails device={device} />}

          <section className="mt-5 rounded-lg border border-[var(--separator)]">
            <div className="border-b border-[var(--separator)] px-4 py-3"><h3 className="m-0 text-xs font-semibold">Detected capabilities</h3><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Every value becomes a typed, automation-ready capability</p></div>
            <div className="grid grid-cols-2 gap-px bg-[var(--separator)] max-sm:grid-cols-1">
              {device.observations.map((observation) => (
                <div key={`${observation.kind}:${observation.unit ?? ""}:${String(observation.value)}`} className="flex items-center justify-between gap-3 bg-[var(--surface)] px-4 py-3"><div className="min-w-0"><strong className="block truncate text-[11px] capitalize">{observation.kind.replaceAll("_", " ")}</strong><small className="text-[9px] text-[var(--text-muted)]">{observation.writable ? "Sensor and control" : "Sensor"}</small></div><span className="shrink-0 text-xs font-semibold">{formatCapabilityStateValue(observation.value, observation.unit)}</span></div>
              ))}
            </div>
          </section>

          <details className="mt-4 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
            <summary className="cursor-pointer list-none text-xs font-semibold">Connection details</summary>
            <dl className="mt-3 grid grid-cols-2 gap-3 text-[10px] max-sm:grid-cols-1"><div><dt className="text-[var(--text-muted)]">Protocol</dt><dd className="mt-1 capitalize">{device.protocol}</dd></div><div><dt className="text-[var(--text-muted)]">Signal</dt><dd className="mt-1 flex items-center gap-1"><Signal className="size-3" />{typeof device.rssi === "number" ? `${device.rssi} dBm` : "Not reported"}</dd></div>{device.manufacturer && <div><dt className="text-[var(--text-muted)]">Manufacturer</dt><dd className="mt-1">{device.manufacturer}</dd></div>}{device.model && <div><dt className="text-[var(--text-muted)]">Model</dt><dd className="mt-1">{device.model}</dd></div>}{device.provider && <><div><dt className="text-[var(--text-muted)]">Provider location</dt><dd className="mt-1">{device.provider.location_name ?? "Not reported"}</dd></div><div><dt className="text-[var(--text-muted)]">Provider room</dt><dd className="mt-1">{device.provider.room_name ?? "Not assigned"}</dd></div><div className="col-span-2 max-sm:col-span-1"><dt className="text-[var(--text-muted)]">Provider device ID</dt><dd className="mt-1 break-all font-mono">{device.provider.device_id}</dd></div></>}<div className="col-span-2 max-sm:col-span-1"><dt className="text-[var(--text-muted)]">Address</dt><dd className="mt-1 break-all font-mono">{device.address}</dd></div></dl>
          </details>

          {claim.isError && <p role="alert" className="mt-4 rounded-md bg-red-500/10 px-3 py-2 text-[10px] text-red-600">Haven couldn’t add this {homeScoped ? "service" : "device"}. Check its connection, then try again.</p>}
          <div className="mt-5 flex justify-end gap-2"><button type="button" onClick={onClose} className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-4 text-xs font-medium text-[var(--text)]">Cancel</button><button type="submit" disabled={claim.isPending || (!homeScoped && !roomId) || !name.trim()} className="inline-flex min-h-10 items-center gap-2 rounded-md border-0 bg-[var(--accent)] px-4 text-xs font-semibold text-white disabled:opacity-50"><Check className="size-4" />{claim.isPending ? "Adding…" : homeScoped ? "Add to Services" : "Add to Haven"}</button></div>
        </form>
      </section>
  );
}

function suggestedRoomId(device: DiscoveredDevice, rooms: Room[]) {
  const providerRoom = device.provider?.room_name?.trim().toLowerCase();
  return rooms.find((room) => room.name.trim().toLowerCase() === providerRoom)?.id
    ?? rooms[0]?.id
    ?? "";
}
