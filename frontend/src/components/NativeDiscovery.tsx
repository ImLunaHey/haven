import { Bluetooth, Radio, Signal } from "lucide-react";
import { useNativeDiscoveryQuery } from "../queries/useNativeDiscoveryQuery";

export default function NativeDiscovery() {
  const { data: devices = [], isLoading } = useNativeDiscoveryQuery();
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
            <article key={device.address}>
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
            </article>
          ))}
        </div>
      ) : (
        <p className="native-empty">
          {isLoading
            ? "Checking nearby adapters…"
            : "No native Bluetooth sensors discovered yet. Enable Bluetooth in haven.toml to scan."}
        </p>
      )}
    </div>
  );
}
