import { useState } from "react";
import type { AppData } from "../appTypes";
import DeviceDetailModal from "../components/DeviceDetailModal";
import DeviceRow from "../components/DeviceRow";
import NetworkClientModal from "../components/NetworkClientModal";
import Page from "../components/Page";
import SectionTitle from "../components/SectionTitle";
import NetworkDeviceCard from "../components/NetworkDeviceCard";
import NetworkDeviceModal from "../components/NetworkDeviceModal";
import { useNetworkQuery } from "../queries/useNetworkQuery";
import { useCamerasQuery } from "../queries/useCamerasQuery";
import CameraCard from "../components/CameraCard";
import CameraDetailModal from "../components/CameraDetailModal";
import { FlaskConical, ShieldCheck } from "lucide-react";
import { Link } from "react-router-dom";
export default function Devices({ data }: { data: AppData }) {
  const network = useNetworkQuery();
  const cameras = useCamerasQuery();
  const [selectedDeviceId, setSelectedDeviceId] = useState<string | null>(null);
  const [selectedNetworkDeviceId, setSelectedNetworkDeviceId] = useState<string | null>(null);
  const [selectedPortIndex, setSelectedPortIndex] = useState<number | null>(null);
  const [selectedClientId, setSelectedClientId] = useState<string | null>(null);
  const [selectedCameraId, setSelectedCameraId] = useState<string | null>(null);
  const visibleRooms = data.home.rooms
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
    (network.data?.devices.length ?? 0) +
    (cameras.data?.length ?? 0);
  const selectedRoom = visibleRooms.find((room) => room.devices.some((device) => device.id === selectedDeviceId));
  const selectedDevice = selectedRoom?.devices.find((device) => device.id === selectedDeviceId);
  const selectedNetworkDevice = network.data?.devices.find((device) => device.id === selectedNetworkDeviceId);
  const selectedPort = selectedNetworkDevice?.ports.find((port) => port.index === selectedPortIndex) ?? null;
  const selectedClient = network.data?.clients.find((client) => client.id === selectedClientId);
  const selectedCamera = cameras.data?.find((camera) => camera.id === selectedCameraId) ?? null;
  return (
    <Page
      title="Devices"
      sub={`${deviceCount} devices connected`}
    >
      <div className="mb-4 flex justify-end gap-2">
        <Link
          className="inline-flex min-h-9 items-center justify-center gap-2 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-[11px] font-medium text-[var(--text)] no-underline shadow-sm transition hover:bg-[var(--surface-muted)]"
          to="/certifications"
        >
          <ShieldCheck className="size-4 text-[var(--accent)]" />
          Device acceptance
        </Link>
        <Link
          className="inline-flex min-h-9 items-center justify-center gap-2 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-[11px] font-medium text-[var(--text)] no-underline shadow-sm transition hover:bg-[var(--surface-muted)]"
          to="/settings#virtual-devices"
        >
          <FlaskConical className="size-4 text-[var(--accent)]" />
          Add virtual device
        </Link>
      </div>
      {cameras.data?.length ? (
        <section className="mb-5">
          <SectionTitle title="Cameras" action="Open cameras" actionTo="/cameras" />
          <div className="grid grid-cols-2 gap-3 max-lg:grid-cols-1">
            {cameras.data.map((camera) => <CameraCard key={camera.id} camera={camera} onOpen={() => setSelectedCameraId(camera.id)} />)}
          </div>
        </section>
      ) : null}
      {network.data?.devices.length ? (
        <section className="mb-4">
          <SectionTitle title="Lounge · Network" action="Open network" actionTo="/network" />
          <div className="grid grid-cols-3 gap-3 max-xl:grid-cols-2 max-md:grid-cols-1">
            {network.data.devices.map((device) => (
              <NetworkDeviceCard
                key={device.id}
                device={device}
                onOpen={() => {
                  setSelectedNetworkDeviceId(device.id);
                  setSelectedPortIndex(null);
                }}
                onPortOpen={(port) => {
                  setSelectedNetworkDeviceId(device.id);
                  setSelectedPortIndex(port.index);
                }}
              />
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
                  <DeviceRow key={d.id} device={d} onOpen={() => setSelectedDeviceId(d.id)} />
                ))}
              </div>
            </section>
          ))}
      </div>
      {selectedDevice && selectedRoom && (
        <DeviceDetailModal device={selectedDevice} room={selectedRoom} automations={data.automations} scenes={data.scenes} onClose={() => setSelectedDeviceId(null)} />
      )}
      {selectedNetworkDevice && !selectedClient && (
        <NetworkDeviceModal
          device={selectedNetworkDevice}
          selectedPort={selectedPort}
          clients={
            selectedNetworkDevice.kind === "gateway"
              ? network.data?.clients ?? []
              : (network.data?.clients ?? []).filter((client) => client.connected_to_id === selectedNetworkDevice.id)
          }
          onSelectPort={(port) => setSelectedPortIndex(port?.index ?? null)}
          onSelectClient={(client) => setSelectedClientId(client.id)}
          onClose={() => {
            setSelectedNetworkDeviceId(null);
            setSelectedPortIndex(null);
          }}
        />
      )}
      {selectedClient && <NetworkClientModal client={selectedClient} onClose={() => setSelectedClientId(null)} />}
      {selectedCamera && <CameraDetailModal camera={selectedCamera} onClose={() => setSelectedCameraId(null)} />}
    </Page>
  );
}
