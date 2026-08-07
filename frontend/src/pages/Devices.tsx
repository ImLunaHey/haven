import type { Room } from "../types";
import DeviceRow from "../components/DeviceRow";
import Page from "../components/Page";
import SectionTitle from "../components/SectionTitle";
export default function Devices({ rooms }: { rooms: Room[] }) {
  return (
    <Page
      title="Devices"
      sub={`${rooms.flatMap((r) => r.devices).length} devices connected`}
    >
      <div className="panels">
        {rooms
          .filter((r) => r.name !== "Outside")
          .map((r) => (
            <section className="panel" key={r.id}>
              <SectionTitle title={r.name} />
              <div className="device-list">
                {r.devices.map((d) => (
                  <DeviceRow key={d.id} device={d} />
                ))}
              </div>
            </section>
          ))}
      </div>
    </Page>
  );
}
