import { useHealthQuery } from "../queries/useHealthQuery";
import Page from "../components/Page";
import SectionTitle from "../components/SectionTitle";
import SettingRow from "../components/SettingRow";
import AppearancePicker from "../components/AppearancePicker";
import LocalePicker from "../components/LocalePicker";
import { useTranslation } from "react-i18next";
import NativeDiscovery from "../components/NativeDiscovery";
import type { Room } from "../types";
export default function SettingsPage({ connected, rooms }: { connected: boolean; rooms: Room[] }) {
  const { t } = useTranslation();
  const { data: health } = useHealthQuery();
  const uptime = health
    ? `${Math.floor(health.uptime_seconds / 60)} minutes`
    : "Checking…";
  return (
    <Page title="Settings" sub="Haven is designed to stay quietly dependable">
      <div className="settings-grid">
        <section className="panel settings-section">
          <SectionTitle title={t("settings.appearance")} />
          <p className="setting-description">
            {t("settings.appearanceHelp")}
          </p>
          <AppearancePicker />
        </section>
        <section className="panel settings-section">
          <SectionTitle title={t("settings.language")} />
          <LocalePicker />
        </section>
        <section className="panel settings-section">
          <SectionTitle title={t("settings.system")} />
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
          <SectionTitle title={t("settings.integrations")} />
          {Object.entries(health?.integrations ?? {}).map(([name, status]) => (
            <SettingRow
              key={name}
              label={name === "mqtt" ? "MQTT" : name.charAt(0).toUpperCase() + name.slice(1)}
              value={status.replaceAll("_", " ")}
              good={status === "connected"}
            />
          ))}
          <NativeDiscovery rooms={rooms} />
        </section>
        <section className="panel settings-section">
          <SectionTitle title={t("settings.network")} />
          <SettingRow label="Frontend" value={location.host} />
          <SettingRow label="API routing" value="Same-origin proxy" good />
          <SettingRow label="Access" value="Local network & Tailscale" good />
        </section>
        <section className="panel settings-section">
          <SectionTitle title={t("settings.privacy")} />
          <SettingRow label="Cloud dependency" value="None" good />
          <SettingRow label="Telemetry" value="Stored locally" good />
          <SettingRow
            label="Simulation mode"
            value={health?.integrations.simulation ?? "Checking…"}
            good={health?.integrations.simulation === "connected"}
          />
        </section>
      </div>
    </Page>
  );
}
