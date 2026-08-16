import type { LucideIcon } from "lucide-react";
import { X } from "lucide-react";
import type { IntegrationSettings } from "../types";
import AppleTvIntegrationForm from "./AppleTvIntegrationForm";
import BluetoothIntegrationForm from "./BluetoothIntegrationForm";
import BoschShcIntegrationForm from "./BoschShcIntegrationForm";
import EspHomeIntegrationForm from "./EspHomeIntegrationForm";
import DoorBirdIntegrationForm from "./DoorBirdIntegrationForm";
import FloIntegrationForm from "./FloIntegrationForm";
import GdacsIntegrationForm from "./GdacsIntegrationForm";
import GithubIntegrationForm from "./GithubIntegrationForm";
import GoogleCastIntegrationForm from "./GoogleCastIntegrationForm";
import HomeKitIntegrationForm from "./HomeKitIntegrationForm";
import HueIntegrationForm from "./HueIntegrationForm";
import IppIntegrationForm from "./IppIntegrationForm";
import LifxIntegrationForm from "./LifxIntegrationForm";
import MatterIntegrationForm from "./MatterIntegrationForm";
import NestIntegrationForm from "./NestIntegrationForm";
import NetatmoIntegrationForm from "./NetatmoIntegrationForm";
import NukiIntegrationForm from "./NukiIntegrationForm";
import YaleXsIntegrationForm from "./YaleXsIntegrationForm";
import OnvifIntegrationForm from "./OnvifIntegrationForm";
import PsnIntegrationForm from "./PsnIntegrationForm";
import RailIntegrationForm from "./RailIntegrationForm";
import RokuIntegrationForm from "./RokuIntegrationForm";
import ReolinkIntegrationForm from "./ReolinkIntegrationForm";
import RoborockIntegrationForm from "./RoborockIntegrationForm";
import RingIntegrationForm from "./RingIntegrationForm";
import RpiPowerIntegrationForm from "./RpiPowerIntegrationForm";
import SamsungTvIntegrationForm from "./SamsungTvIntegrationForm";
import ShellyIntegrationForm from "./ShellyIntegrationForm";
import SnmpIntegrationForm from "./SnmpIntegrationForm";
import SonosIntegrationForm from "./SonosIntegrationForm";
import SmartThingsIntegrationForm from "./SmartThingsIntegrationForm";
import SwitchBotIntegrationForm from "./SwitchBotIntegrationForm";
import TahomaIntegrationForm from "./TahomaIntegrationForm";
import TuyaCloudIntegrationForm from "./TuyaCloudIntegrationForm";
import TasmotaIntegrationForm from "./TasmotaIntegrationForm";
import TflIntegrationForm from "./TflIntegrationForm";
import ThreadIntegrationForm from "./ThreadIntegrationForm";
import TpLinkIntegrationForm from "./TpLinkIntegrationForm";
import UpnpIntegrationForm from "./UpnpIntegrationForm";
import UsgsEarthquakesIntegrationForm from "./UsgsEarthquakesIntegrationForm";
import WledIntegrationForm from "./WledIntegrationForm";
import WizIntegrationForm from "./WizIntegrationForm";
import ZWaveIntegrationForm from "./ZWaveIntegrationForm";
import ZigbeeIntegrationForm from "./ZigbeeIntegrationForm";

export type IntegrationId = Exclude<keyof IntegrationSettings, "config_writable">;

export default function IntegrationSetupDialog({ id, name, icon: Icon, settings, onClose }: {
  id: IntegrationId;
  name: string;
  icon: LucideIcon;
  settings: IntegrationSettings;
  onClose: () => void;
}) {
  return <section aria-labelledby="integration-setup-title">
    <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-xl">
      <span className="grid size-9 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Icon className="size-4" /></span>
      <div className="min-w-0 flex-1"><h2 id="integration-setup-title" className="m-0 text-sm font-semibold">Set up {name}</h2><p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Stored locally and hot-reloaded after validation</p></div>
      <button aria-label="Close" className="grid size-9 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} type="button"><X className="size-4" /></button>
    </header>
    {id === "bluetooth" && <BluetoothIntegrationForm settings={settings.bluetooth} onCancel={onClose} onSaved={onClose} />}
    {id === "apple_tv" && <AppleTvIntegrationForm settings={settings.apple_tv} onCancel={onClose} onSaved={onClose} />}
    {id === "zigbee" && <ZigbeeIntegrationForm settings={settings.zigbee} onCancel={onClose} onSaved={onClose} />}
    {id === "matter" && <MatterIntegrationForm settings={settings.matter} onCancel={onClose} onSaved={onClose} />}
    {id === "thread" && <ThreadIntegrationForm settings={settings.thread} onCancel={onClose} onSaved={onClose} />}
    {id === "homekit" && <HomeKitIntegrationForm settings={settings.homekit} onCancel={onClose} onSaved={onClose} />}
    {id === "zwave" && <ZWaveIntegrationForm settings={settings.zwave} onCancel={onClose} onSaved={onClose} />}
    {id === "shelly" && <ShellyIntegrationForm settings={settings.shelly} onCancel={onClose} onSaved={onClose} />}
    {id === "tasmota" && <TasmotaIntegrationForm settings={settings.tasmota} onCancel={onClose} onSaved={onClose} />}
    {id === "esphome" && <EspHomeIntegrationForm settings={settings.esphome} onCancel={onClose} onSaved={onClose} />}
    {id === "wled" && <WledIntegrationForm settings={settings.wled} onCancel={onClose} onSaved={onClose} />}
    {id === "hue" && <HueIntegrationForm settings={settings.hue} onCancel={onClose} onSaved={onClose} />}
    {id === "wiz" && <WizIntegrationForm settings={settings.wiz} onCancel={onClose} onSaved={onClose} />}
    {id === "lifx" && <LifxIntegrationForm settings={settings.lifx} onCancel={onClose} onSaved={onClose} />}
    {id === "google_cast" && <GoogleCastIntegrationForm settings={settings.google_cast} onCancel={onClose} onSaved={onClose} />}
    {id === "ipp" && <IppIntegrationForm settings={settings.ipp} onCancel={onClose} onSaved={onClose} />}
    {id === "rpi_power" && <RpiPowerIntegrationForm settings={settings.rpi_power} onCancel={onClose} onSaved={onClose} />}
    {id === "roku" && <RokuIntegrationForm settings={settings.roku} onCancel={onClose} onSaved={onClose} />}
    {id === "psn" && <PsnIntegrationForm settings={settings.psn} onCancel={onClose} onSaved={onClose} />}
    {id === "samsung_tv" && <SamsungTvIntegrationForm settings={settings.samsung_tv} onCancel={onClose} onSaved={onClose} />}
    {id === "upnp" && <UpnpIntegrationForm settings={settings.upnp} onCancel={onClose} onSaved={onClose} />}
    {id === "onvif" && <OnvifIntegrationForm settings={settings.onvif} onCancel={onClose} onSaved={onClose} />}
    {id === "sonos" && <SonosIntegrationForm settings={settings.sonos} onCancel={onClose} onSaved={onClose} />}
    {id === "snmp" && <SnmpIntegrationForm settings={settings.snmp} onCancel={onClose} onSaved={onClose} />}
    {id === "gdacs" && <GdacsIntegrationForm settings={settings.gdacs} onCancel={onClose} onSaved={onClose} />}
    {id === "github" && <GithubIntegrationForm settings={settings.github} onCancel={onClose} onSaved={onClose} />}
    {id === "smartthings" && <SmartThingsIntegrationForm settings={settings.smartthings} onCancel={onClose} onSaved={onClose} />}
    {id === "switchbot" && <SwitchBotIntegrationForm settings={settings.switchbot} onCancel={onClose} onSaved={onClose} />}
    {id === "tahoma" && <TahomaIntegrationForm settings={settings.tahoma} onCancel={onClose} onSaved={onClose} />}
    {id === "flo" && <FloIntegrationForm settings={settings.flo} onCancel={onClose} onSaved={onClose} />}
    {id === "doorbird" && <DoorBirdIntegrationForm settings={settings.doorbird} onCancel={onClose} onSaved={onClose} />}
    {id === "tuya" && <TuyaCloudIntegrationForm id="tuya" name="Tuya" settings={settings.tuya} onCancel={onClose} onSaved={onClose} />}
    {id === "smart_life" && <TuyaCloudIntegrationForm id="smart_life" name="Smart Life" settings={settings.smart_life} onCancel={onClose} onSaved={onClose} />}
    {id === "tp_link" && <TpLinkIntegrationForm settings={settings.tp_link} onCancel={onClose} onSaved={onClose} />}
    {id === "reolink" && <ReolinkIntegrationForm settings={settings.reolink} onCancel={onClose} onSaved={onClose} />}
    {id === "roborock" && <RoborockIntegrationForm settings={settings.roborock} onCancel={onClose} onSaved={onClose} />}
    {id === "ring" && <RingIntegrationForm settings={settings.ring} onCancel={onClose} onSaved={onClose} />}
    {id === "nest" && <NestIntegrationForm settings={settings.nest} onCancel={onClose} onSaved={onClose} />}
    {id === "netatmo" && <NetatmoIntegrationForm settings={settings.netatmo} onCancel={onClose} onSaved={onClose} />}
    {id === "nuki" && <NukiIntegrationForm settings={settings.nuki} onCancel={onClose} onSaved={onClose} />}
    {id === "bosch_shc" && <BoschShcIntegrationForm settings={settings.bosch_shc} onCancel={onClose} onSaved={onClose} />}
    {id === "august" && <YaleXsIntegrationForm brand="august" name="August" settings={settings.august} onCancel={onClose} onSaved={onClose} />}
    {id === "yale" && <YaleXsIntegrationForm brand="yale" name="Yale Home" settings={settings.yale} onCancel={onClose} onSaved={onClose} />}
    {id === "tfl" && <TflIntegrationForm settings={settings.tfl} onCancel={onClose} onSaved={onClose} />}
    {id === "rail" && <RailIntegrationForm settings={settings.rail} onCancel={onClose} onSaved={onClose} />}
    {id === "usgs_earthquakes" && <UsgsEarthquakesIntegrationForm settings={settings.usgs_earthquakes} onCancel={onClose} onSaved={onClose} />}
  </section>;
}
