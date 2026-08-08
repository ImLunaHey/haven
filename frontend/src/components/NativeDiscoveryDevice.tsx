import { Bluetooth, Plus, Signal } from "lucide-react";
import type { DiscoveredDevice, Room } from "../types";

export default function NativeDiscoveryDevice({
  device,
  rooms,
  pending,
  onClaim,
}: {
  device: DiscoveredDevice;
  rooms: Room[];
  pending: boolean;
  onClaim: (roomId: string) => void;
}) {
  return (
    <article>
      <span>
        <Bluetooth />
      </span>
      <div>
        <b>{device.name}</b>
        <small>
          {device.observations
            .slice(0, 3)
            .map(
              (observation) =>
                observation.kind.replaceAll("_", " ") +
                " " +
                String(observation.value) +
                (observation.unit ?? ""),
            )
            .join(" · ")}
        </small>
      </div>
      {device.rssi !== undefined && (
        <i>
          <Signal /> {device.rssi} dBm
        </i>
      )}
      <form
        onSubmit={(event) => {
          event.preventDefault();
          const form = new FormData(event.currentTarget);
          onClaim(String(form.get("room")));
        }}
      >
        <select name="room" aria-label={`Room for ${device.name}`}>
          {rooms.map((room) => (
            <option value={room.id} key={room.id}>
              {room.name}
            </option>
          ))}
        </select>
        <button disabled={!rooms.length || pending} type="submit">
          <Plus /> {pending ? "Adding…" : "Add"}
        </button>
      </form>
    </article>
  );
}
