import type { Room } from "../types";
import Page from "../components/Page";
import RoomCard from "../components/RoomCard";
export default function Rooms({ rooms }: { rooms: Room[] }) {
  return (
    <Page title="Rooms" sub="Comfort and control, room by room">
      <div className="room-grid large">
        {rooms
          .filter((r) => r.name !== "Outside")
          .map((r, i) => (
            <RoomCard room={r} index={i} key={r.id} />
          ))}
      </div>
    </Page>
  );
}
