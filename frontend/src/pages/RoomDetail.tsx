import { ArrowLeft, Thermometer } from "lucide-react";
import { NavLink, useParams } from "react-router-dom";
import { api } from "../api";
import {
  capability,
  displayValue,
  numericValue,
  roomCapability,
} from "../domain";
import type { AppData } from "../appTypes";
import DeviceRow from "../components/DeviceRow";
import MiniChart from "../components/MiniChart";
import SectionTitle from "../components/SectionTitle";
import NotFoundPage from "./NotFoundPage";
export default function RoomDetail({ data }: { data: AppData }) {
  const { id } = useParams();
  const room = data.home.rooms.find((r) => r.id === id);
  if (!room) return <NotFoundPage />;
  const temp = roomCapability(room, "temperature");
  const thermostat = room.devices.find((d) =>
    capability(d, "target_temperature"),
  );
  const target = thermostat && capability(thermostat, "target_temperature");
  const adjust = (delta: number) =>
    thermostat &&
    target &&
    api.command(
      thermostat.id,
      target.id,
      Math.round((numericValue(target) + delta) * 2) / 2,
    );
  return (
    <>
      <div className="hero">
        <NavLink to="/rooms">
          <ArrowLeft />
        </NavLink>
        <div>
          <p>ROOM</p>
          <h1>{room.name}</h1>
          <span>
            {displayValue(temp)} ·{" "}
            {displayValue(roomCapability(room, "humidity"))}
          </span>
        </div>
      </div>
      <div className="detail-grid">
        <section className="panel climate">
          <SectionTitle title="Climate" />
          <div className="climate-now">
            <Thermometer />
            <strong>{displayValue(temp)}</strong>
            <span>Comfortable</span>
          </div>
          {target && (
            <div className="target-control">
              <div>
                <small>Target temperature</small>
                <b>{displayValue(target)}</b>
              </div>
              <button onClick={() => adjust(-0.5)}>−</button>
              <button onClick={() => adjust(0.5)}>+</button>
            </div>
          )}
          <MiniChart capability={temp} />
        </section>
        <section className="panel">
          <SectionTitle title="Devices" action="View all" actionTo="/devices" />
          <div className="device-list">
            {room.devices
              .filter((d) =>
                d.capabilities.some(
                  (c) => c.writable && c.kind !== "target_temperature",
                ),
              )
              .map((d) => (
                <DeviceRow key={d.id} device={d} />
              ))}
          </div>
        </section>
      </div>
    </>
  );
}
