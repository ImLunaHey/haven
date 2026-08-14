import { ChevronRight, Circle, Droplets, Thermometer } from "lucide-react";
import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import { displayValue, roomCapability } from "../domain";
import type { HouseholdContext, Room } from "../types";

function hasHomeSignal(room: Room) {
  return room.devices.length > 0
    || Boolean(roomCapability(room, "temperature"))
    || Boolean(roomCapability(room, "humidity"))
    || Boolean(roomCapability(room, "occupancy"));
}

export default function HomeRoomList({
  context,
  rooms,
}: {
  context?: HouseholdContext;
  rooms: Room[];
}) {
  const { t } = useTranslation();
  const occupiedRooms = new Set(context?.occupied_rooms ?? []);
  const visibleRooms = rooms
    .filter((room) => room.name !== "Outside" && hasHomeSignal(room))
    .sort((left, right) => {
      const leftOccupied = occupiedRooms.has(left.name) ? 1 : 0;
      const rightOccupied = occupiedRooms.has(right.name) ? 1 : 0;
      return rightOccupied - leftOccupied || right.devices.length - left.devices.length;
    });

  if (visibleRooms.length === 0) {
    return <p className="m-0 rounded-xl border border-dashed border-[var(--separator)] p-4 text-[11px] text-[var(--text-muted)]">{t("home.roomsWaiting")}</p>;
  }

  return (
    <div className="grid overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm lg:grid-cols-2">
      {visibleRooms.map((room) => {
        const temperature = roomCapability(room, "temperature");
        const humidity = roomCapability(room, "humidity");
        const occupied = occupiedRooms.has(room.name)
          || roomCapability(room, "occupancy")?.value === true;
        const available = room.devices.filter((device) => device.available).length;
        return (
          <Link
            className="group flex min-w-0 items-center gap-3 border-b border-[var(--separator)] p-4 text-inherit no-underline last:border-b-0 hover:bg-[var(--surface-hover)] [&:nth-child(odd)]:lg:border-r [&:nth-child(n+3)]:lg:border-b-0"
            key={room.id}
            to={`/rooms/${room.id}`}
          >
            <span className={`grid size-9 shrink-0 place-items-center rounded-lg ${occupied ? "bg-emerald-500/10 text-emerald-500" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>
              <Circle className="size-3.5" fill={occupied ? "currentColor" : "none"} />
            </span>
            <span className="min-w-0 flex-1">
              <span className="flex items-baseline gap-2">
                <strong className="truncate text-xs">{room.name}</strong>
                {occupied && <small className="shrink-0 text-[8px] font-semibold text-emerald-500">{t("home.occupied")}</small>}
              </span>
              <span className="mt-1 flex min-w-0 items-center gap-2 text-[9px] text-[var(--text-muted)]">
                {temperature && <span className="inline-flex items-center gap-1"><Thermometer className="size-3" />{displayValue(temperature)}</span>}
                {humidity && <span className="inline-flex items-center gap-1"><Droplets className="size-3" />{displayValue(humidity)}</span>}
                <span className="truncate">{t("home.devicesAvailable", { available, total: room.devices.length })}</span>
              </span>
            </span>
            <ChevronRight className="size-4 shrink-0 text-[var(--text-subtle)] transition group-hover:text-[var(--accent)]" />
          </Link>
        );
      })}
    </div>
  );
}
