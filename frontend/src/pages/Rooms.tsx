import type { Home } from "../types";
import Page from "../components/Page";
import RoomCard from "../components/RoomCard";
import AreaManager from "../components/AreaManager";
export default function Rooms({ home }: { home: Home }) {
  return (
    <Page title="Rooms" sub="Comfort and control, room by room">
      <div className="room-grid large">
        {home.rooms
          .filter((r) => r.name !== "Outside")
          .map((r, i) => (
            <RoomCard room={r} index={i} key={r.id} />
          ))}
      </div>
      <AreaManager home={home} />
    </Page>
  );
}
