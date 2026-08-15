import { useHealthQuery } from "../queries/useHealthQuery";
import Page from "../components/Page";
import SectionTitle from "../components/SectionTitle";
import SettingRow from "../components/SettingRow";
import AppearancePicker from "../components/AppearancePicker";
import LocalePicker from "../components/LocalePicker";
import { useTranslation } from "react-i18next";
import NativeDiscovery from "../components/NativeDiscovery";
import { useAuthStatusQuery } from "../queries/useAuthStatusQuery";
import { useLogout } from "../queries/useLogout";
import BackupControls from "../components/BackupControls";
import IntegrationOnboarding from "../components/IntegrationOnboarding";
import HouseholdPresencePanel from "../components/HouseholdPresencePanel";
import VirtualDeviceLab from "../components/VirtualDeviceLab";
import NotificationPolicySettings from "../components/NotificationPolicySettings";
import NotificationDestinations from "../components/NotificationDestinations";
import ZigbeeCommissioningPanel from "../components/ZigbeeCommissioningPanel";
import MatterCommissioningPanel from "../components/MatterCommissioningPanel";
import HomeKitCommissioningPanel from "../components/HomeKitCommissioningPanel";
import ZWaveCommissioningPanel from "../components/ZWaveCommissioningPanel";
import { useIntegrationSettingsQuery } from "../queries/useIntegrationSettingsQuery";
import SettingsSectionNav from "../components/SettingsSectionNav";
import { settingsSectionFromHash, type SettingsSection } from "../settingsSections";
import { useLocation, useNavigate } from "react-router-dom";
import type { AppData } from "../appTypes";
import RuntimeHealthPanel from "../components/RuntimeHealthPanel";
import AuthSecurityPanel from "../components/AuthSecurityPanel";
export default function SettingsPage({ connected, data }: { connected: boolean; data: AppData }) {
  const { t } = useTranslation();
  const route = useLocation();
  const navigate = useNavigate();
  const { data: health } = useHealthQuery();
  const { data: auth } = useAuthStatusQuery();
  const logout = useLogout();
  const integrations = useIntegrationSettingsQuery();
  const rooms = data.home.rooms;
  const section = settingsSectionFromHash(route.hash);
  const integrationStatuses = Object.entries(health?.integrations ?? {}).filter(([name]) => name !== "brrr");
  const inactiveStatuses = new Set(["disabled", "unconfigured", "empty"]);
  const activeIntegrationStatuses = integrationStatuses.filter(([, status]) => !inactiveStatuses.has(status));
  const readyIntegrations = activeIntegrationStatuses.filter(([, status]) => status === "connected" || status === "ready").length;
  const selectSection = (next: SettingsSection) => {
    navigate(next === "devices" ? "/settings" : `/settings#${next}`, { replace: true });
  };
  return (
    <Page title="Settings" sub="Haven is designed to stay quietly dependable">
      <section className="mb-5 grid grid-cols-3 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-sm:grid-cols-1">
        <div className="flex items-center justify-between gap-3 border-r border-[var(--separator)] px-4 py-3 max-sm:border-b max-sm:border-r-0"><span><b className="block text-[11px]">Haven service</b><small className="text-[9px] text-[var(--text-muted)]">Core and database</small></span><strong className={health?.status === "ok" ? "text-[11px] text-[var(--success)]" : "text-[11px] text-[var(--warning)]"}>{health?.status === "ok" ? "Operational" : "Checking…"}</strong></div>
        <div className="flex items-center justify-between gap-3 border-r border-[var(--separator)] px-4 py-3 max-sm:border-b max-sm:border-r-0"><span><b className="block text-[11px]">Live updates</b><small className="text-[9px] text-[var(--text-muted)]">Realtime home state</small></span><strong className={connected ? "text-[11px] text-[var(--success)]" : "text-[11px] text-[var(--warning)]"}>{connected ? "Connected" : "Reconnecting"}</strong></div>
        <div className="flex items-center justify-between gap-3 px-4 py-3"><span><b className="block text-[11px]">Connections</b><small className="text-[9px] text-[var(--text-muted)]">Active controllers ready</small></span><strong className="text-[11px]">{readyIntegrations}/{activeIntegrationStatuses.length}</strong></div>
      </section>

      <SettingsSectionNav active={section} onChange={selectSection} />

      {section === "devices" && <div className="settings-grid [display:grid] [grid-template-columns:repeat(2,1fr)] [gap:17px] max-[720px]:[grid-template-columns:1fr]">
        <IntegrationOnboarding />
        <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px] col-span-full">
          <SectionTitle title="Active connection status" />
          {activeIntegrationStatuses.map(([name, status]) => (
            <SettingRow
              key={name}
              label={name === "mqtt" ? "MQTT" : name.charAt(0).toUpperCase() + name.slice(1)}
              value={status.replaceAll("_", " ")}
              good={status === "connected" || status === "ready"}
            />
          ))}
          {!activeIntegrationStatuses.length && <p className="m-0 text-[10px] text-[var(--text-muted)]">No controllers are active yet. Choose one above to connect your first device.</p>}
          {integrations.data?.zigbee.enabled && <ZigbeeCommissioningPanel />}
          {integrations.data?.matter.enabled && <MatterCommissioningPanel />}
          {integrations.data?.homekit.enabled && <HomeKitCommissioningPanel />}
          {integrations.data?.zwave.enabled && <ZWaveCommissioningPanel />}
          <NativeDiscovery rooms={rooms} />
        </section>
      </div>}

      {section === "household" && <div className="settings-grid [display:grid] [grid-template-columns:repeat(2,1fr)] [gap:17px] max-[720px]:[grid-template-columns:1fr]">
        <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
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
                className="setting-action [width:100%] [margin-top:13px] [padding:10px_12px] [border:1px_solid_var(--separator)] [border-radius:11px] [color:#b2404d] [background:var(--surface-muted)] [font-size:10px] [font-weight:650] [[data-theme=dark]_&]:[color:#e599a1]"
                disabled={logout.isPending}
                onClick={() => logout.mutate()}
              >
                {logout.isPending ? "Signing out…" : t("auth.signOut")}
              </button>
            </>
          )}
        </section>
        {auth?.enabled && auth.user && <AuthSecurityPanel />}
        <HouseholdPresencePanel />
      </div>}

      {section === "notifications" && <div className="settings-grid [display:grid] [grid-template-columns:repeat(2,1fr)] [gap:17px] max-[720px]:[grid-template-columns:1fr]">
        <NotificationPolicySettings />
        <NotificationDestinations />
      </div>}

      {section === "appearance" && <div className="settings-grid [display:grid] [grid-template-columns:repeat(2,1fr)] [gap:17px] max-[720px]:[grid-template-columns:1fr]">
        <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
          <SectionTitle title={t("settings.appearance")} />
          <p className="setting-description [margin:-4px_0_16px] [color:var(--text-muted)] [font-size:11px] [[data-theme=dark]_&]:[color:var(--text-muted)]">
            {t("settings.appearanceHelp")}
          </p>
          <AppearancePicker />
        </section>
        <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
          <SectionTitle title={t("settings.language")} />
          <LocalePicker />
        </section>
      </div>}

      {section === "system" && <div className="settings-grid [display:grid] [grid-template-columns:repeat(2,1fr)] [gap:17px] max-[720px]:[grid-template-columns:1fr]">
        <RuntimeHealthPanel connected={connected} data={data} health={health} />
        <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
          <SectionTitle title={t("settings.network")} />
          <SettingRow label="Frontend" value={window.location.host} />
          <SettingRow label="API routing" value="Same-origin proxy" good />
          <SettingRow label="Access" value="Local network & Tailscale" good />
        </section>
        <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
          <SectionTitle title={t("settings.privacy")} />
          <SettingRow label="Core cloud dependency" value="None" good />
          <SettingRow label="Telemetry" value="Stored locally" good />
        </section>
        <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
          <SectionTitle title={t("backup.title")} />
          <BackupControls
            canRestore={!auth?.enabled || auth.user?.role === "owner"}
          />
        </section>
      </div>}

      {section === "developer" && <div className="settings-grid [display:grid] [grid-template-columns:repeat(2,1fr)] [gap:17px] max-[720px]:[grid-template-columns:1fr]">
        <VirtualDeviceLab rooms={rooms} />
      </div>}
    </Page>
  );
}
