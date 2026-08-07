import {
  Activity,
  AirVent,
  Bell,
  Check,
  Film,
  Lightbulb,
  Lock,
  Thermometer,
  Users,
  Wind,
} from "lucide-react";
import { api } from "../api";
import { countActiveLights, displayValue, roomCapability } from "../domain";
import type { AppData } from "../appTypes";
import Metric from "../components/Metric";
import SectionTitle from "../components/SectionTitle";
import RoomCard from "../components/RoomCard";
export default function Dashboard({
  data,
  onNotifications,
}: {
  data: AppData;
  onNotifications: () => void;
}) {
  const lounge = data.home.rooms.find((r) => r.name === "Lounge")!,
    outside = data.home.rooms.find((r) => r.name === "Outside")!;
  return (
    <>
      <header>
        <div>
          <p className="eyebrow">FRIDAY, 7 AUGUST</p>
          <h1>
            Good morning <span>☀️</span>
          </h1>
          <p>Everything looks good at home.</p>
        </div>
        <button
          className="round"
          onClick={onNotifications}
          aria-label="Open notifications"
        >
          <Bell size={19} />
          <i />
        </button>
      </header>
      <section className="metrics">
        <Metric
          icon={<Thermometer />}
          label="Inside"
          value={displayValue(roomCapability(lounge, "temperature"))}
        />
        <Metric
          icon={<Wind />}
          label="Outside"
          value={displayValue(roomCapability(outside, "temperature"))}
        />
        <Metric icon={<Activity />} label="Air quality" value="Excellent" />
        <Metric icon={<Check />} label="Alerts" value="None" />
      </section>
      <SectionTitle
        title="Favourite scenes"
        action="View all"
        actionTo="/scenes"
      />
      <div className="scenes">
        {data.scenes.map((s, i) => (
          <button key={s.id} onClick={() => api.activateScene(s.id)}>
            <span className={`scene-icon s${i}`}>
              <Film />
            </span>
            <b>{s.name}</b>
            <small>
              {s.actions.length ? `${s.actions.length} devices` : "Ready"}
            </small>
          </button>
        ))}
      </div>
      <SectionTitle title="Your home" action="All rooms" actionTo="/rooms" />
      <div className="room-grid">
        {data.home.rooms
          .filter((r) => r.name !== "Outside")
          .map((r, i) => (
            <RoomCard key={r.id} room={r} index={i} />
          ))}
      </div>
      <SectionTitle title="At a glance" />
      <div className="glance">
        <Metric
          icon={<Lightbulb />}
          label="Lights"
          value={`${countActiveLights(data.home)} on`}
        />
        <Metric icon={<Lock />} label="Security" value="All secure" />
        <Metric icon={<Users />} label="Presence" value="Home" />
        <Metric icon={<AirVent />} label="Fans" value="1 on" />
      </div>
    </>
  );
}
