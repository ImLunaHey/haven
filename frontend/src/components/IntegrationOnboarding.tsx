import { Activity, Bluetooth, Bot, Cast, Check, ChevronRight, CircuitBoard, Cloud, Cpu, Cctv, Gamepad2, Gauge, GitBranch, HousePlug, KeyRound, Lightbulb, LoaderCircle, Printer, Radio, RadioTower, Router, ShieldAlert, Speaker, TrainFront, Tv, Unplug, Wifi, Zap } from "lucide-react";
import { useManager } from "@lucid-softworks/dialog-manager";
import { useIntegrationControllersQuery } from "../queries/useIntegrationControllersQuery";
import { useIntegrationSettingsQuery } from "../queries/useIntegrationSettingsQuery";
import IntegrationSetupDialog, { type IntegrationId } from "./IntegrationSetupDialog";
import { openHavenDialog } from "../dialogs";
import type { IntegrationSettings } from "../types";

const integrations = [
  { id: "apple_tv" as const, name: "Apple TV & HomePod", summary: "Automatic local media, push state, pairing and remote control", icon: Tv },
  { id: "bluetooth" as const, name: "Bluetooth", summary: "BTHome, iBeacon, and local GATT devices", icon: Bluetooth },
  { id: "zigbee" as const, name: "Zigbee", summary: "Direct coordinator, sensors, lights and energy", icon: RadioTower },
  { id: "matter" as const, name: "Matter", summary: "Apple Home multi-admin, Thread and Wi-Fi", icon: Cpu },
  { id: "thread" as const, name: "Thread", summary: "Automatic local border-router and mesh visibility", icon: RadioTower },
  { id: "homekit" as const, name: "HomeKit", summary: "Direct local HAP accessories over IP and Bluetooth", icon: HousePlug },
  { id: "zwave" as const, name: "Z-Wave", summary: "Direct USB radio with S2, SmartStart and Long Range", icon: Radio },
  { id: "shelly" as const, name: "Shelly", summary: "Direct local relays, lights, covers, sensors and energy", icon: Wifi },
  { id: "tasmota" as const, name: "Tasmota", summary: "Local HTTP relays, lights, shutters, fans and meters", icon: Gauge },
  { id: "esphome" as const, name: "ESPHome", summary: "Encrypted Native API with live entity discovery and control", icon: CircuitBoard },
  { id: "wled" as const, name: "WLED", summary: "Live LED segments, presets, effects, palettes and colour", icon: Lightbulb },
  { id: "hue" as const, name: "Philips Hue", summary: "Native bridge lights, remotes, motion sensors and scenes", icon: Zap },
  { id: "wiz" as const, name: "WiZ", summary: "Direct LAN lights, plugs, fans, remotes and occupancy", icon: Lightbulb },
  { id: "lifx" as const, name: "LIFX", summary: "Native LAN lights with smooth HSBK transitions", icon: Lightbulb },
  { id: "google_cast" as const, name: "Google Cast", summary: "Automatic local speakers, displays and media control", icon: Cast },
  { id: "ipp" as const, name: "Printers", summary: "Automatic local IPP status, jobs, and supplies", icon: Printer },
  { id: "rpi_power" as const, name: "Raspberry Pi power", summary: "Native under-voltage, throttling and thermal diagnostics", icon: Cpu },
  { id: "roku" as const, name: "Roku", summary: "Automatic local players, TVs, apps and full remote control", icon: Tv },
  { id: "psn" as const, name: "PlayStation Network", summary: "Distinct consoles plus account-wide activity and trophies", icon: Gamepad2 },
  { id: "samsung_tv" as const, name: "Samsung TV", summary: "Local discovery, private pairing, applications and remote control", icon: Tv },
  { id: "upnp" as const, name: "UPnP / IGD", summary: "Automatic gateways, media devices and Xbox 360 presence", icon: Router },
  { id: "onvif" as const, name: "ONVIF cameras", summary: "Native discovery, private live video, events and PTZ", icon: Cctv },
  { id: "sonos" as const, name: "Sonos", summary: "Direct local groups, queues, favourites, alarms and sound", icon: Speaker },
  { id: "snmp" as const, name: "SNMP", summary: "Local UPS, NAS, PDU and network telemetry with secure control", icon: RadioTower },
  { id: "gdacs" as const, name: "Global disaster alerts", summary: "Official multi-hazard alerts with configurable severity", icon: ShieldAlert },
  { id: "github" as const, name: "GitHub repository", summary: "Read-only repository health, activity, and metadata", icon: GitBranch },
  { id: "smartthings" as const, name: "SmartThings", summary: "Account devices, sensors, energy and native control", icon: Cloud },
  { id: "switchbot" as const, name: "SwitchBot", summary: "Account locks, curtains, blinds, garage doors and radiator heating", icon: Cloud },
  { id: "tahoma" as const, name: "Somfy TaHoma local", summary: "Local coverings, access, heating, alarm panels and sirens", icon: HousePlug },
  { id: "flo" as const, name: "Flo by Moen", summary: "Water shutoff valves, leak detectors, pressure, flow and usage", icon: Cloud },
  { id: "doorbird" as const, name: "DoorBird", summary: "Local doorbell events, snapshots, protected relays and talkback", icon: Cctv },
  { id: "nuki" as const, name: "Nuki Bridge", summary: "Direct local locks, door sensors and intercom Openers", icon: KeyRound },
  { id: "bosch_shc" as const, name: "Bosch Smart Home", summary: "Direct local heating, covers, alarms, sensors and energy", icon: HousePlug },
  { id: "tuya" as const, name: "Tuya", summary: "Linked cloud-project devices, sensors, energy and control", icon: Cloud },
  { id: "smart_life" as const, name: "Smart Life", summary: "Linked app-account devices through the Tuya cloud API", icon: Cloud },
  { id: "tp_link" as const, name: "TP-Link Kasa & Tapo", summary: "Direct LAN plugs, lights, energy and controls", icon: Wifi },
  { id: "reolink" as const, name: "Reolink", summary: "Local cameras, doorbells, recorders, detections and controls", icon: Cctv },
  { id: "roborock" as const, name: "Roborock", summary: "Account vacuums with live state and native cleaning controls", icon: Bot },
  { id: "ring" as const, name: "Ring", summary: "Account doorbells, cameras, chimes and intercom controls", icon: Cctv },
  { id: "nest" as const, name: "Google Nest", summary: "Official thermostat, camera and doorbell Device Access", icon: Cloud },
  { id: "netatmo" as const, name: "Netatmo", summary: "Official Energy, Security, Weather and Aircare account", icon: Cloud },
  { id: "august" as const, name: "August", summary: "Official account locks, keypads and doorbells", icon: Cloud },
  { id: "yale" as const, name: "Yale Home", summary: "Official account locks, keypads and doorbells", icon: Cloud },
  { id: "tfl" as const, name: "Transport for London", summary: "Live rail estimates, routes, and disruption status", icon: TrainFront },
  { id: "rail" as const, name: "European rail", summary: "Live Eurostar, TGV, Intercités and TER estimates", icon: TrainFront },
  { id: "usgs_earthquakes" as const, name: "USGS Earthquakes", summary: "Official past-day hazard feed with magnitude, place and tsunami state", icon: Activity },
];

function integrationSetting(settings: IntegrationSettings, id: IntegrationId) {
  return (settings as Partial<Record<IntegrationId, { enabled: boolean }>>)[id];
}

export default function IntegrationOnboarding({
  canConfigure = true,
  showErrorDetails = false,
}: {
  canConfigure?: boolean;
  showErrorDetails?: boolean;
}) {
  const settingsQuery = useIntegrationSettingsQuery(canConfigure);
  const controllers = useIntegrationControllersQuery();
  const dialogs = useManager();
  const settings = settingsQuery.data;

  if (!canConfigure) {
    return <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
      <h2 className="m-0 text-sm font-semibold">Device setup is restricted</h2>
      <p className="mb-0 mt-2 text-[10px] leading-relaxed text-[var(--text-muted)]">Only the household owner can view or change integration credentials and controller configuration. You can still use devices shared with your account.</p>
    </section>;
  }

  if (settingsQuery.isPending) {
    return <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px] flex min-h-36 items-center justify-center gap-2 text-xs text-[var(--text-muted)]"><LoaderCircle className="size-4 animate-spin" />Preparing device setup…</section>;
  }
  if (settingsQuery.isError || !settings) {
    return <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
      <p role="alert" className="m-0 text-xs font-semibold text-[var(--danger)]">Device setup could not be loaded.</p>
      <p className="mb-0 mt-2 text-[10px] leading-relaxed text-[var(--text-muted)]">Haven could not read the local integration configuration. Try again after checking the service status.</p>
      {showErrorDetails && settingsQuery.error instanceof Error && <div className="mt-3 rounded-md bg-[var(--surface-muted)] p-3 text-left">
        <p className="m-0 break-words font-mono text-[9px] font-semibold leading-relaxed text-[var(--text)]">{settingsQuery.error.message}</p>
        {settingsQuery.error.stack && <pre className="mb-0 mt-2 max-h-40 overflow-auto whitespace-pre-wrap break-words border-t border-[var(--separator)] pt-2 font-mono text-[9px] leading-relaxed text-[var(--text-muted)]" tabIndex={0}>{settingsQuery.error.stack}</pre>}
      </div>}
    </section>;
  }

  const missingIntegrations = integrations.filter(({ id }) => !integrationSetting(settings, id));
  const enabledCount = integrations.filter(({ id }) => integrationSetting(settings, id)?.enabled).length;
  const openIntegration = (id: IntegrationId, name: string, icon: typeof Unplug) => {
    openHavenDialog(dialogs, {
      id: `integration-${id}`,
      ariaLabel: `Set up ${name}`,
      size: "lg",
      render: (close) => <IntegrationSetupDialog id={id} name={name} icon={icon} settings={settings} onClose={close} />,
    });
  };

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px] col-span-full overflow-hidden p-0!" aria-labelledby="integration-onboarding-title">
      <div className="flex items-start gap-4 border-b border-[var(--separator)] p-5 max-sm:p-4">
        <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-[var(--accent-soft)] text-[var(--accent)]"><Unplug className="size-4.5" /></span>
        <div className="min-w-0 flex-1">
          <h2 id="integration-onboarding-title" className="m-0 text-sm font-semibold">Connect real devices</h2>
          <p className="m-0 mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">Enable a native controller here, then pair and assign devices to rooms. Changes are validated, saved, and applied without restarting Haven.</p>
        </div>
        <span className="shrink-0 rounded-full bg-[var(--surface-muted)] px-2.5 py-1 text-[9px] text-[var(--text-muted)]">{enabledCount} of {integrations.length} enabled</span>
      </div>

      <div className="grid grid-cols-2 divide-x divide-y divide-[var(--separator)] max-md:grid-cols-1 max-md:divide-x-0">
        {integrations.map(({ id, name, summary, icon: Icon }) => {
          const entry = integrationSetting(settings, id);
          const configured = entry?.enabled === true;
          const updateRequired = !entry;
          const controller = controllers.data?.find((item) => item.id === id);
          const operational = controller?.status === "ready" || controller?.status === "connected";
          return (
            <button
              aria-label={`Configure ${name}`}
              className="group flex min-w-0 items-center gap-3 border-0 bg-transparent p-5 text-left text-[var(--text)] transition hover:bg-[var(--surface-muted)] focus-visible:z-1 focus-visible:outline-2 focus-visible:outline-inset focus-visible:outline-[var(--accent)] max-sm:p-4"
              disabled={!settings.config_writable || updateRequired}
              key={id}
              onClick={() => openIntegration(id, name, Icon)}
              type="button"
            >
              <span className={`grid size-10 shrink-0 place-items-center rounded-xl ${configured ? "bg-[var(--accent-soft)] text-[var(--accent)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}><Icon className="size-4.5" /></span>
              <span className="min-w-0 flex-1"><span className="flex items-center gap-2"><b className="text-xs">{name}</b>{updateRequired ? <span className="text-[8px] font-semibold uppercase tracking-wide text-[var(--warning)]">Update required</span> : configured && <span className={`inline-flex items-center gap-1 text-[8px] font-semibold uppercase tracking-wide ${operational ? "text-[var(--success)]" : "text-[var(--text-muted)]"}`}><Check className="size-2.5" />{operational ? "Ready" : controller?.status.replaceAll("_", " ") ?? "Enabled"}</span>}</span><small className="mt-1 block text-[9px] leading-relaxed text-[var(--text-muted)]">{summary}</small></span>
              <ChevronRight className="size-4 shrink-0 text-[var(--text-muted)] transition-transform group-hover:translate-x-0.5" />
            </button>
          );
        })}
      </div>

      {missingIntegrations.length > 0 && <div role="alert" className="border-t border-[color-mix(in_srgb,var(--warning)_35%,var(--separator))] bg-[color-mix(in_srgb,var(--warning)_7%,var(--surface))] px-5 py-4">
        <p className="m-0 text-[10px] font-semibold text-[var(--warning)]">Haven service update required</p>
        <p className="mb-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">This interface is newer than the running Haven service. Restart the service to finish updating device setup.</p>
        {showErrorDetails && <p className="mb-0 mt-2 font-mono text-[8px] text-[var(--text-muted)]">Missing: {missingIntegrations.map(({ id }) => id).join(", ")}</p>}
      </div>}

      {!settings.config_writable && <p role="alert" className="m-0 border-t border-[var(--separator)] px-5 py-3 text-[10px] text-[var(--warning)]">Create a haven.toml file and restart once before configuring integrations from this screen.</p>}

    </section>
  );
}
