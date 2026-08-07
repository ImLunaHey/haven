import { useQuery } from "@tanstack/react-query";
import type { Health } from "../types";
import Page from "../components/Page";
import SectionTitle from "../components/SectionTitle";
import SettingRow from "../components/SettingRow";
export default function SettingsPage({ connected }: { connected: boolean }) {
  const { data: health } = useQuery({
    queryKey: ["health"],
    queryFn: () =>
      fetch("/api/health").then(
        (response) => response.json() as Promise<Health>,
      ),
    refetchInterval: 10_000,
  });
  const uptime = health
    ? `${Math.floor(health.uptime_seconds / 60)} minutes`
    : "Checking…";
  return (
    <Page title="Settings" sub="Haven is designed to stay quietly dependable">
      <div className="settings-grid">
        <section className="panel settings-section">
          <SectionTitle title="System" />
          <SettingRow
            label="Haven service"
            value={health?.status === "ok" ? "Operational" : "Checking…"}
            good={health?.status === "ok"}
          />
          <SettingRow
            label="Realtime connection"
            value={connected ? "Connected" : "Reconnecting"}
            good={connected}
          />
          <SettingRow label="Service uptime" value={uptime} />
          <SettingRow
            label="AppDatabase"
            value={health?.database ?? "Checking…"}
            good={health?.database === "connected"}
          />
        </section>
        <section className="panel settings-section">
          <SectionTitle title="Integrations" />
          {Object.entries(health?.integrations ?? {}).map(([name, status]) => (
            <SettingRow
              key={name}
              label={name === "mqtt" ? "MQTT" : "Simulation"}
              value={status.replaceAll("_", " ")}
              good={status === "connected"}
            />
          ))}
        </section>
        <section className="panel settings-section">
          <SectionTitle title="Network" />
          <SettingRow label="Frontend" value={location.host} />
          <SettingRow label="API routing" value="Same-origin proxy" good />
          <SettingRow label="Access" value="Local network & Tailscale" good />
        </section>
        <section className="panel settings-section">
          <SectionTitle title="Privacy" />
          <SettingRow label="Cloud dependency" value="None" good />
          <SettingRow label="Telemetry" value="Stored locally" good />
          <SettingRow label="Simulation mode" value="Enabled" good />
        </section>
      </div>
    </Page>
  );
}
