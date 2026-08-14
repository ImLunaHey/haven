import { ArrowLeft } from "lucide-react";
import { useManager } from "@lucid-softworks/dialog-manager";
import { NavLink, useParams } from "react-router-dom";
import { displayValue, roomCapabilityReading } from "../domain";
import type { AppData } from "../appTypes";
import DeviceRow from "../components/DeviceRow";
import DeviceDetailModal from "../components/DeviceDetailModal";
import RoomEnvironmentPanel from "../components/RoomEnvironmentPanel";
import RoomPowerSummary from "../components/RoomPowerSummary";
import SectionTitle from "../components/SectionTitle";
import { roomArtwork } from "../components/roomArtwork";
import NotFoundPage from "./NotFoundPage";
import { openHavenDialog } from "../dialogs";
export default function RoomDetail({ data }: { data: AppData }) {
  const dialogs = useManager();
  const { id } = useParams();
  const room = data.home.rooms.find((r) => r.id === id);
  if (!room) return <NotFoundPage />;
  const openDevice = (device: (typeof room.devices)[number]) => {
    openHavenDialog(dialogs, {
      id: `device-${device.id}`,
      ariaLabel: `${device.name} details`,
      size: "xl",
      render: (close) => <DeviceDetailModal device={device} locationName={room.name} automations={data.automations} scenes={data.scenes} onClose={close} />,
    });
  };
  const temp = roomCapabilityReading(room, "temperature");
  const humidity = roomCapabilityReading(room, "humidity");
  const retainedEnvironment = [temp, humidity].some((reading) => reading && !reading.device.available);
  const roomImage = roomArtwork(room.name);
  return (
    <>
      <div className="relative -mx-[clamp(24px,3.2vw,48px)] -mt-7.5 mb-4.5 flex h-56 isolate items-end gap-5 overflow-hidden bg-[linear-gradient(15deg,#0c1423dd,#0c142344),linear-gradient(140deg,#bda58f,#4c5b50)] px-[clamp(24px,3.2vw,48px)] py-9 text-white max-[720px]:-mx-2.5 max-[720px]:mt-0 max-[720px]:h-47.5 max-[720px]:px-4 max-[720px]:py-6">
        {roomImage && <><img alt="" aria-hidden="true" className="absolute inset-0 -z-2 size-full object-cover object-center" decoding="async" src={roomImage} /><span aria-hidden="true" className="absolute inset-0 -z-1 bg-[linear-gradient(15deg,#0c1423e6,#0c142344)]" /></>}
        <NavLink className="self-start rounded-full bg-black/30 p-2 text-white backdrop-blur-sm" to="/rooms">
          <ArrowLeft className="size-5" />
        </NavLink>
        <div>
          <p className="mb-1 text-[10px] tracking-widest">ROOM</p>
          <h1 className="mb-1 text-3xl font-semibold">{room.name}</h1>
          <span className="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm">
            <span>{displayValue(temp?.capability)} · {displayValue(humidity?.capability)}</span>
            {retainedEnvironment && <span className="rounded bg-amber-950/55 px-1.5 py-0.5 text-[10px] font-medium text-amber-100">Last recorded</span>}
            <span aria-hidden="true">·</span>
            <RoomPowerSummary roomId={room.id} />
          </span>
        </div>
      </div>
      <div className="grid min-w-0 grid-cols-[minmax(0,1.55fr)_minmax(280px,0.75fr)] gap-4.5 max-[900px]:grid-cols-1">
        <RoomEnvironmentPanel room={room} />
        <section className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm">
          <SectionTitle title="Devices" action="View all" actionTo="/devices" />
          <div className="grid gap-1">
            {room.devices.map((d) => (
                <DeviceRow key={d.id} device={d} onOpen={() => openDevice(d)} />
              ))}
          </div>
        </section>
      </div>
    </>
  );
}
