import { useHealthQuery } from "../queries/useHealthQuery";
import Page from "../components/Page";
import SectionTitle from "../components/SectionTitle";
import SettingRow from "../components/SettingRow";
import AppearancePicker from "../components/AppearancePicker";
import LocalePicker from "../components/LocalePicker";
import { useTranslation } from "react-i18next";
import NativeDiscovery from "../components/NativeDiscovery";
import type { Room } from "../types";
import { useAuthStatusQuery } from "../queries/useAuthStatusQuery";
import { useLogout } from "../queries/useLogout";
import BackupControls from "../components/BackupControls";
import IntegrationOnboarding from "../components/IntegrationOnboarding";
import HouseholdPresencePanel from "../components/HouseholdPresencePanel";
import VirtualDeviceLab from "../components/VirtualDeviceLab";
import NotificationDeliverySettings from "../components/NotificationDeliverySettings";
import ZigbeeCommissioningPanel from "../components/ZigbeeCommissioningPanel";
import MatterCommissioningPanel from "../components/MatterCommissioningPanel";
import HomeKitCommissioningPanel from "../components/HomeKitCommissioningPanel";
import ZWaveCommissioningPanel from "../components/ZWaveCommissioningPanel";
import { useIntegrationSettingsQuery } from "../queries/useIntegrationSettingsQuery";
export default function SettingsPage({ connected, rooms }: { connected: boolean; rooms: Room[] }) {
  const { t } = useTranslation();
  const { data: health } = useHealthQuery();
  const { data: auth } = useAuthStatusQuery();
  const logout = useLogout();
  const integrations = useIntegrationSettingsQuery();
  const uptime = health
    ? `${Math.floor(health.uptime_seconds / 60)} minutes`
    : "Checking…";
  return (
    <Page title="Settings" sub="Haven is designed to stay quietly dependable">
      <div className="settings-grid">
        <IntegrationOnboarding />
        <section className="panel settings-section">
          <SectionTitle title="Access" />
          <SettingRow
            label="Authentication"
            value={auth?.enabled ? "Protected" : "Local development unlocked"}
            good={auth?.enabled}
          />
          {auth?.user && (
            <>
              <SettingRow label="Signed in as" value={auth.user.name} />
              <SettingRow
                label="Permission"
                value={auth.user.role.charAt(0).toUpperCase() + auth.user.role.slice(1)}
              />
              <button
                className="setting-action"
                disabled={logout.isPending}
                onClick={() => logout.mutate()}
              >
                {logout.isPending ? "Signing out…" : t("auth.signOut")}
              </button>
            </>
          )}
        </section>
        <HouseholdPresencePanel />
        <VirtualDeviceLab rooms={rooms} />
        <NotificationDeliverySettings />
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
            label="Database"
            value={health?.database ?? "Checking…"}
            good={health?.database === "connected"}
          />
        </section>
        <section className="panel settings-section">
          <SectionTitle title={t("settings.integrations")} />
          {Object.entries(health?.integrations ?? {}).filter(([name]) => name !== "brrr").map(([name, status]) => (
            <SettingRow
              key={name}
              label={name === "mqtt" ? "MQTT" : name.charAt(0).toUpperCase() + name.slice(1)}
              value={status.replaceAll("_", " ")}
              good={status === "connected"}
            />
          ))}
          {integrations.data?.zigbee.enabled && <ZigbeeCommissioningPanel />}
          {integrations.data?.matter.enabled && <MatterCommissioningPanel />}
          {integrations.data?.homekit.enabled && <HomeKitCommissioningPanel />}
          {integrations.data?.zwave.enabled && <ZWaveCommissioningPanel />}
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
          <SettingRow label="Core cloud dependency" value="None" good />
          <SettingRow label="Telemetry" value="Stored locally" good />
        </section>
        <section className="panel settings-section">
          <SectionTitle title={t("backup.title")} />
          <BackupControls
            canRestore={!auth?.enabled || auth.user?.role === "owner"}
          />
        </section>
      </div>
    </Page>
  );
}
