import { ChevronRight } from "lucide-react";
import { NavLink } from "react-router-dom";
import { displayValue, roomCapability } from "../domain";
import type { Room } from "../types";
export default function RoomCard({
  room,
  index,
}: {
  room: Room;
  index: number;
}) {
  const occupied = roomCapability(room, "occupancy")?.value === true;
  return (
    <NavLink to={`/rooms/${room.id}`} className="room-card">
      <div className={`room-image room-${index}`}>
        <span>{occupied ? "Occupied" : "Quiet"}</span>
      </div>
      <div className="room-body">
        <h3>
          {room.name}
          <ChevronRight />
        </h3>
        <div>
          <b>{displayValue(roomCapability(room, "temperature"))}</b>
          <span>·</span>
          <span>{displayValue(roomCapability(room, "humidity"))}</span>
        </div>
        <small>{room.devices.length} devices</small>
      </div>
    </NavLink>
  );
}
