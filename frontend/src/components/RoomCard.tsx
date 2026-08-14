import { ChevronRight } from "lucide-react";
import { NavLink } from "react-router-dom";
import { displayValue, roomCapability } from "../domain";
import type { Room } from "../types";
import { roomArtwork } from "./roomArtwork";

const roomTones = [
  "from-[#d4b18d] to-[#87674b]",
  "from-[#ddd2c4] to-[#9c836c]",
  "from-[#d6cabf] to-[#8d7167]",
  "from-[#89927f] to-[#2f4036]",
  "from-[#c7d2dd] to-[#778899]",
] as const;
export default function RoomCard({
  room,
  index,
}: {
  room: Room;
  index: number;
}) {
  const occupied = roomCapability(room, "occupancy")?.value === true;
  const roomImage = roomArtwork(room.name);
  return (
    <NavLink to={`/rooms/${room.id}`} className="overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] text-inherit no-underline shadow-sm transition-colors hover:bg-[var(--surface-hover)]">
      <div className={`relative aspect-video bg-linear-to-br ${roomTones[index % roomTones.length]}`}>
        {roomImage && <img alt="" aria-hidden="true" className="absolute inset-0 size-full object-cover object-center" decoding="async" loading="lazy" src={roomImage} />}
        <span className="absolute right-2 top-2 z-1 rounded bg-[#101317b8] px-2 py-1 text-[9px] text-white">{occupied ? "Occupied" : "Quiet"}</span>
      </div>
      <div className="px-3 py-2.5">
        <h3 className="mb-1 flex items-center justify-between text-xs font-semibold">
          {room.name}
          <ChevronRight className="size-3.5 text-[var(--text-muted)]" />
        </h3>
        <div className="flex gap-1 text-[9px]">
          <b>{displayValue(roomCapability(room, "temperature"))}</b>
          <span>·</span>
          <span>{displayValue(roomCapability(room, "humidity"))}</span>
        </div>
        <small className="text-[9px] text-[var(--text-muted)]">{room.devices.length} devices</small>
      </div>
    </NavLink>
  );
}
