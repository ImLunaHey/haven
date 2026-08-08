import { Radio } from "lucide-react";
import { useNativeDiscoveryQuery } from "../queries/useNativeDiscoveryQuery";
import { useClaimDiscoveredDevice } from "../queries/useClaimDiscoveredDevice";
import type { Room } from "../types";
import NativeDiscoveryDevice from "./NativeDiscoveryDevice";

export default function NativeDiscovery({ rooms }: { rooms: Room[] }) {
  const { data: devices = [], isLoading } = useNativeDiscoveryQuery();
  const claim = useClaimDiscoveredDevice();
  const targetRooms = rooms.filter((room) => room.name !== "Outside");
  return (
    <div className="native-discovery">
      <div className="native-discovery-head">
        <span>
          <Radio />
        </span>
        <div>
          <b>Native device discovery</b>
          <small>Direct adapters · no MQTT bridge required</small>
        </div>
        <i>{devices.length} nearby</i>
      </div>
      {devices.length ? (
        <div className="native-device-list">
          {devices.map((device) => (
            <NativeDiscoveryDevice
              key={device.address}
              device={device}
              rooms={targetRooms}
              pending={claim.isPending}
              onClaim={(roomId) =>
                claim.mutate({
                  address: device.address,
                  room_id: roomId,
                  name: device.name,
                })
              }
            />
          ))}
        </div>
      ) : (
        <p className="native-empty">
          {isLoading
            ? "Checking nearby adapters…"
            : "No native Bluetooth sensors discovered yet. Enable Bluetooth in haven.toml to scan."}
        </p>
      )}
      {claim.isError && (
        <p className="native-error">Couldn’t add that device. It may already belong to your home.</p>
      )}
    </div>
  );
}
