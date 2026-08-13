import { Activity, Bluetooth, Cast, Check, ChevronRight, CircuitBoard, Cpu, Cctv, Gamepad2, Gauge, GitBranch, HousePlug, Lightbulb, LoaderCircle, Printer, Radio, RadioTower, Router, ShieldAlert, Speaker, TrainFront, Tv, Unplug, Wifi, X, Zap } from "lucide-react";
import { useEffect, useState } from "react";
import { useIntegrationControllersQuery } from "../queries/useIntegrationControllersQuery";
import { useIntegrationSettingsQuery } from "../queries/useIntegrationSettingsQuery";
import BluetoothIntegrationForm from "./BluetoothIntegrationForm";
import MatterIntegrationForm from "./MatterIntegrationForm";
import ThreadIntegrationForm from "./ThreadIntegrationForm";
import HomeKitIntegrationForm from "./HomeKitIntegrationForm";
import ZigbeeIntegrationForm from "./ZigbeeIntegrationForm";
import ZWaveIntegrationForm from "./ZWaveIntegrationForm";
import ShellyIntegrationForm from "./ShellyIntegrationForm";
import TasmotaIntegrationForm from "./TasmotaIntegrationForm";
import EspHomeIntegrationForm from "./EspHomeIntegrationForm";
import WledIntegrationForm from "./WledIntegrationForm";
import HueIntegrationForm from "./HueIntegrationForm";
import WizIntegrationForm from "./WizIntegrationForm";
import LifxIntegrationForm from "./LifxIntegrationForm";
import UpnpIntegrationForm from "./UpnpIntegrationForm";
import GoogleCastIntegrationForm from "./GoogleCastIntegrationForm";
import GdacsIntegrationForm from "./GdacsIntegrationForm";
import GithubIntegrationForm from "./GithubIntegrationForm";
import TflIntegrationForm from "./TflIntegrationForm";
import RailIntegrationForm from "./RailIntegrationForm";
import IppIntegrationForm from "./IppIntegrationForm";
import RpiPowerIntegrationForm from "./RpiPowerIntegrationForm";
import RokuIntegrationForm from "./RokuIntegrationForm";
import PsnIntegrationForm from "./PsnIntegrationForm";
import OnvifIntegrationForm from "./OnvifIntegrationForm";
import SonosIntegrationForm from "./SonosIntegrationForm";
import AppleTvIntegrationForm from "./AppleTvIntegrationForm";
import SnmpIntegrationForm from "./SnmpIntegrationForm";
import SamsungTvIntegrationForm from "./SamsungTvIntegrationForm";
import UsgsEarthquakesIntegrationForm from "./UsgsEarthquakesIntegrationForm";

type IntegrationId = "apple_tv" | "bluetooth" | "zigbee" | "matter" | "thread" | "homekit" | "zwave" | "shelly" | "tasmota" | "esphome" | "wled" | "hue" | "wiz" | "lifx" | "google_cast" | "ipp" | "rpi_power" | "roku" | "psn" | "samsung_tv" | "upnp" | "onvif" | "sonos" | "snmp" | "gdacs" | "github" | "tfl" | "rail" | "usgs_earthquakes";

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
  { id: "tfl" as const, name: "Transport for London", summary: "Live rail estimates, routes, and disruption status", icon: TrainFront },
  { id: "rail" as const, name: "European rail", summary: "Live Eurostar, TGV, Intercités and TER estimates", icon: TrainFront },
  { id: "usgs_earthquakes" as const, name: "USGS Earthquakes", summary: "Official past-day hazard feed with magnitude, place and tsunami state", icon: Activity },
];

export default function IntegrationOnboarding() {
  const settingsQuery = useIntegrationSettingsQuery();
  const controllers = useIntegrationControllersQuery();
  const [selected, setSelected] = useState<IntegrationId | null>(null);
  const settings = settingsQuery.data;

  useEffect(() => {
    if (!selected) return;
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") setSelected(null);
    };
    window.addEventListener("keydown", closeOnEscape);
    return () => {
      document.body.style.overflow = previousOverflow;
      window.removeEventListener("keydown", closeOnEscape);
    };
  }, [selected]);

  if (settingsQuery.isPending) {
    return <section className="panel settings-section flex min-h-36 items-center justify-center gap-2 text-xs text-[var(--text-muted)]"><LoaderCircle className="size-4 animate-spin" />Preparing device setup…</section>;
  }
  if (settingsQuery.isError || !settings) {
    return <section className="panel settings-section"><p role="alert" className="m-0 text-xs text-[var(--danger)]">Device setup is temporarily unavailable.</p></section>;
  }

  const enabledCount = integrations.filter(({ id }) => settings[id].enabled).length;
  const selectedIntegration = integrations.find(({ id }) => id === selected);
  const SelectedIcon = selectedIntegration?.icon ?? Unplug;
  const close = () => setSelected(null);

  return (
    <section className="panel settings-section col-span-full overflow-hidden p-0!" aria-labelledby="integration-onboarding-title">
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
          const configured = settings[id].enabled;
          const controller = controllers.data?.find((item) => item.id === id);
          const operational = controller?.status === "ready" || controller?.status === "connected";
          return (
            <button
              aria-label={`Configure ${name}`}
              className="group flex min-w-0 items-center gap-3 border-0 bg-transparent p-5 text-left text-[var(--text)] transition hover:bg-[var(--surface-muted)] focus-visible:z-1 focus-visible:outline-2 focus-visible:outline-inset focus-visible:outline-[var(--accent)] max-sm:p-4"
              disabled={!settings.config_writable}
              key={id}
              onClick={() => setSelected(id)}
              type="button"
            >
              <span className={`grid size-10 shrink-0 place-items-center rounded-xl ${configured ? "bg-[var(--accent-soft)] text-[var(--accent)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}><Icon className="size-4.5" /></span>
              <span className="min-w-0 flex-1"><span className="flex items-center gap-2"><b className="text-xs">{name}</b>{configured && <span className={`inline-flex items-center gap-1 text-[8px] font-semibold uppercase tracking-wide ${operational ? "text-[var(--success)]" : "text-[var(--text-muted)]"}`}><Check className="size-2.5" />{operational ? "Ready" : controller?.status.replaceAll("_", " ") ?? "Enabled"}</span>}</span><small className="mt-1 block text-[9px] leading-relaxed text-[var(--text-muted)]">{summary}</small></span>
              <ChevronRight className="size-4 shrink-0 text-[var(--text-muted)] transition-transform group-hover:translate-x-0.5" />
            </button>
          );
        })}
      </div>

      {!settings.config_writable && <p role="alert" className="m-0 border-t border-[var(--separator)] px-5 py-3 text-[10px] text-[var(--warning)]">Create a haven.toml file and restart once before configuring integrations from this screen.</p>}

      {selected && selectedIntegration && (
        <div className="fixed inset-0 z-50 grid place-items-center p-4 max-sm:items-end max-sm:p-0" role="presentation">
          <button aria-label="Close integration setup" className="absolute inset-0 border-0 bg-black/50 backdrop-blur-[3px]" onClick={close} type="button" />
          <section aria-labelledby="integration-setup-title" aria-modal="true" className="relative z-1 max-h-[92vh] w-full max-w-2xl overflow-y-auto rounded-2xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-sm:max-h-[94vh] max-sm:rounded-b-none" role="dialog">
            <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-xl">
              <span className="grid size-9 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><SelectedIcon className="size-4" /></span>
              <div className="min-w-0 flex-1"><h2 id="integration-setup-title" className="m-0 text-sm font-semibold">Set up {selectedIntegration.name}</h2><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Stored locally and hot-reloaded after validation</p></div>
              <button aria-label="Close" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={close} type="button"><X className="size-4" /></button>
            </header>
            {selected === "bluetooth" && <BluetoothIntegrationForm settings={settings.bluetooth} onCancel={close} onSaved={close} />}
            {selected === "apple_tv" && <AppleTvIntegrationForm settings={settings.apple_tv} onCancel={close} onSaved={close} />}
            {selected === "zigbee" && <ZigbeeIntegrationForm settings={settings.zigbee} onCancel={close} onSaved={close} />}
            {selected === "matter" && <MatterIntegrationForm settings={settings.matter} onCancel={close} onSaved={close} />}
            {selected === "thread" && <ThreadIntegrationForm settings={settings.thread} onCancel={close} onSaved={close} />}
            {selected === "homekit" && <HomeKitIntegrationForm settings={settings.homekit} onCancel={close} onSaved={close} />}
            {selected === "zwave" && <ZWaveIntegrationForm settings={settings.zwave} onCancel={close} onSaved={close} />}
            {selected === "shelly" && <ShellyIntegrationForm settings={settings.shelly} onCancel={close} onSaved={close} />}
            {selected === "tasmota" && <TasmotaIntegrationForm settings={settings.tasmota} onCancel={close} onSaved={close} />}
            {selected === "esphome" && <EspHomeIntegrationForm settings={settings.esphome} onCancel={close} onSaved={close} />}
            {selected === "wled" && <WledIntegrationForm settings={settings.wled} onCancel={close} onSaved={close} />}
            {selected === "hue" && <HueIntegrationForm settings={settings.hue} onCancel={close} onSaved={close} />}
            {selected === "wiz" && <WizIntegrationForm settings={settings.wiz} onCancel={close} onSaved={close} />}
            {selected === "lifx" && <LifxIntegrationForm settings={settings.lifx} onCancel={close} onSaved={close} />}
            {selected === "google_cast" && <GoogleCastIntegrationForm settings={settings.google_cast} onCancel={close} onSaved={close} />}
            {selected === "ipp" && <IppIntegrationForm settings={settings.ipp} onCancel={close} onSaved={close} />}
            {selected === "rpi_power" && <RpiPowerIntegrationForm settings={settings.rpi_power} onCancel={close} onSaved={close} />}
            {selected === "roku" && <RokuIntegrationForm settings={settings.roku} onCancel={close} onSaved={close} />}
            {selected === "psn" && <PsnIntegrationForm settings={settings.psn} onCancel={close} onSaved={close} />}
            {selected === "samsung_tv" && <SamsungTvIntegrationForm settings={settings.samsung_tv} onCancel={close} onSaved={close} />}
            {selected === "upnp" && <UpnpIntegrationForm settings={settings.upnp} onCancel={close} onSaved={close} />}
            {selected === "onvif" && <OnvifIntegrationForm settings={settings.onvif} onCancel={close} onSaved={close} />}
            {selected === "sonos" && <SonosIntegrationForm settings={settings.sonos} onCancel={close} onSaved={close} />}
            {selected === "snmp" && <SnmpIntegrationForm settings={settings.snmp} onCancel={close} onSaved={close} />}
            {selected === "gdacs" && <GdacsIntegrationForm settings={settings.gdacs} onCancel={close} onSaved={close} />}
            {selected === "github" && <GithubIntegrationForm settings={settings.github} onCancel={close} onSaved={close} />}
            {selected === "tfl" && <TflIntegrationForm settings={settings.tfl} onCancel={close} onSaved={close} />}
            {selected === "rail" && <RailIntegrationForm settings={settings.rail} onCancel={close} onSaved={close} />}
            {selected === "usgs_earthquakes" && <UsgsEarthquakesIntegrationForm settings={settings.usgs_earthquakes} onCancel={close} onSaved={close} />}
          </section>
        </div>
      )}
    </section>
  );
}
