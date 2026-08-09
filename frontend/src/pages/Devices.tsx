import type { Room } from "../types";
import DeviceRow from "../components/DeviceRow";
import Page from "../components/Page";
import SectionTitle from "../components/SectionTitle";
import NetworkDeviceCard from "../components/NetworkDeviceCard";
import { useNetworkQuery } from "../queries/useNetworkQuery";
export default function Devices({ rooms }: { rooms: Room[] }) {
  const network = useNetworkQuery();
  const visibleRooms = rooms
    .filter((room) => room.name !== "Outside")
    .map((room) => ({
      ...room,
      devices: room.devices.filter(
        (device) =>
          !(
            device.metadata.integration === "unifi" &&
            device.metadata.address?.startsWith("unifi-poe:")
          ),
      ),
    }));
  const deviceCount =
    visibleRooms.flatMap((room) => room.devices).length +
    (network.data?.devices.length ?? 0);
  return (
    <Page
      title="Devices"
      sub={`${deviceCount} devices connected`}
    >
      {network.data?.devices.length ? (
        <section className="mb-4">
          <SectionTitle title="Lounge · Network" action="Open network" actionTo="/network" />
          <div className="grid grid-cols-3 gap-3 max-xl:grid-cols-2 max-md:grid-cols-1">
            {network.data.devices.map((device) => (
              <NetworkDeviceCard key={device.id} device={device} />
            ))}
          </div>
        </section>
      ) : null}
      <div className="grid grid-cols-2 gap-4 max-[760px]:grid-cols-1">
        {visibleRooms
          .filter((room) => room.devices.length > 0)
          .map((r) => (
            <section className="rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm" key={r.id}>
              <SectionTitle title={r.name} />
              <div className="grid gap-1">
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
