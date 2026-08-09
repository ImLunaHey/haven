import { ArrowLeft, Thermometer } from "lucide-react";
import { useState } from "react";
import { NavLink, useParams } from "react-router-dom";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import {
  capability,
  comfortLabel,
  displayValue,
  numericValue,
  roomCapability,
} from "../domain";
import type { AppData } from "../appTypes";
import DeviceRow from "../components/DeviceRow";
import DeviceDetailModal from "../components/DeviceDetailModal";
import MiniChart from "../components/MiniChart";
import SectionTitle from "../components/SectionTitle";
import NotFoundPage from "./NotFoundPage";
export default function RoomDetail({ data }: { data: AppData }) {
  const command = useDeviceCommand();
  const { id } = useParams();
  const room = data.home.rooms.find((r) => r.id === id);
  const [selectedDeviceId, setSelectedDeviceId] = useState<string | null>(null);
  const selectedDevice = room?.devices.find((device) => device.id === selectedDeviceId);
  if (!room) return <NotFoundPage />;
  const temp = roomCapability(room, "temperature");
  const thermostat = room.devices.find((d) =>
    capability(d, "target_temperature"),
  );
  const target = thermostat && capability(thermostat, "target_temperature");
  const adjust = (delta: number) =>
    thermostat &&
    target &&
    command.mutate({
      deviceId: thermostat.id,
      capabilityId: target.id,
      value: Math.round((numericValue(target) + delta) * 2) / 2,
    });
  return (
    <>
      <div className="-mx-[clamp(24px,3.2vw,48px)] -mt-7.5 mb-4.5 flex h-56 items-end gap-5 bg-[linear-gradient(15deg,#0c1423dd,#0c142344),linear-gradient(140deg,#bda58f,#4c5b50)] px-[clamp(24px,3.2vw,48px)] py-9 text-white max-[720px]:-mx-2.5 max-[720px]:mt-0 max-[720px]:h-47.5 max-[720px]:px-4 max-[720px]:py-6">
        <NavLink className="self-start rounded-full bg-white/15 p-2 text-white" to="/rooms">
          <ArrowLeft className="size-5" />
        </NavLink>
        <div>
          <p className="mb-1 text-[10px] tracking-widest">ROOM</p>
          <h1 className="mb-1 text-3xl font-semibold">{room.name}</h1>
          <span className="text-sm">
            {displayValue(temp)} ·{" "}
            {displayValue(roomCapability(room, "humidity"))}
          </span>
        </div>
      </div>
      <div className="grid grid-cols-[1.2fr_1fr] gap-4.5 max-[760px]:grid-cols-1">
        <section className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm">
          <SectionTitle title="Climate" />
          <div className="grid grid-cols-[38px_1fr] items-center">
            <Thermometer className="row-span-2 text-[var(--accent)]" />
            <strong className="text-3xl">{displayValue(temp)}</strong>
            <span className="text-xs text-emerald-500">{comfortLabel(temp)}</span>
          </div>
          {target && (
            <div className="mt-4 flex items-center gap-2 rounded-md bg-[var(--surface-muted)] p-2">
              <div className="flex flex-1 flex-col">
                <small className="text-[9px] text-[var(--text-muted)]">Target temperature</small>
                <b className="text-sm">{displayValue(target)}</b>
              </div>
              <button className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface)]" disabled={command.isPending} onClick={() => adjust(-0.5)}>−</button>
              <button className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface)]" disabled={command.isPending} onClick={() => adjust(0.5)}>+</button>
            </div>
          )}
          <MiniChart capability={temp} />
        </section>
        <section className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm">
          <SectionTitle title="Devices" action="View all" actionTo="/devices" />
          <div className="grid gap-1">
            {room.devices
              .filter((d) =>
                d.capabilities.some(
                  (c) => c.writable && c.kind !== "target_temperature",
                ),
              )
              .map((d) => (
                <DeviceRow key={d.id} device={d} onOpen={() => setSelectedDeviceId(d.id)} />
              ))}
          </div>
        </section>
      </div>
      {selectedDevice && (
        <DeviceDetailModal device={selectedDevice} room={room} automations={data.automations} scenes={data.scenes} onClose={() => setSelectedDeviceId(null)} />
      )}
    </>
  );
}
