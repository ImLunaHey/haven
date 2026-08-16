import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { DialogManagerProvider } from "@lucid-softworks/dialog-manager";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import BluetoothIntegrationForm from "../components/BluetoothIntegrationForm";
import IntegrationOnboarding from "../components/IntegrationOnboarding";
import MatterIntegrationForm from "../components/MatterIntegrationForm";
import HomeKitIntegrationForm from "../components/HomeKitIntegrationForm";
import ZigbeeIntegrationForm from "../components/ZigbeeIntegrationForm";
import ZWaveIntegrationForm from "../components/ZWaveIntegrationForm";
import ShellyIntegrationForm from "../components/ShellyIntegrationForm";
import TasmotaIntegrationForm from "../components/TasmotaIntegrationForm";
import EspHomeIntegrationForm from "../components/EspHomeIntegrationForm";
import WledIntegrationForm from "../components/WledIntegrationForm";
import HueIntegrationForm from "../components/HueIntegrationForm";
import WizIntegrationForm from "../components/WizIntegrationForm";
import LifxIntegrationForm from "../components/LifxIntegrationForm";
import type { IntegrationSettings } from "../types";
import SnmpIntegrationForm from "../components/SnmpIntegrationForm";
import PsnIntegrationForm from "../components/PsnIntegrationForm";
import TpLinkIntegrationForm from "../components/TpLinkIntegrationForm";
import ReolinkIntegrationForm from "../components/ReolinkIntegrationForm";
import RoborockIntegrationForm from "../components/RoborockIntegrationForm";
import RingIntegrationForm from "../components/RingIntegrationForm";

vi.mock("../api", () => ({
  api: {
    integrationControllers: vi.fn(),
    integrationSettings: vi.fn(),
    updateIntegrationSettings: vi.fn(),
    registerHueBridge: vi.fn(),
    discoverHueBridges: vi.fn(),
    discoverShellyDevices: vi.fn(),
    discoverTpLinkDevices: vi.fn(),
    discoverOnvifCameras: vi.fn(),
    samsungTvDevices: vi.fn(),
    authorizeSamsungTv: vi.fn(),
    forgetSamsungTvAuthorization: vi.fn(),
    requestRoborockCode: vi.fn(),
    completeRoborockLogin: vi.fn(),
    completeRingLogin: vi.fn(),
  },
}));

const settings: IntegrationSettings = {
  config_writable: true,
  apple_tv: { enabled: false, scan_seconds: 30, search_seconds: 5 },
  bluetooth: {
    enabled: false,
    adapter: "auto",
    active_scan: false,
    encrypted_device_count: 1,
    gatt_device_count: 0,
  },
  zigbee: {
    enabled: false,
    transport: "tcp://10.0.0.20:6638",
    channel: 15,
  },
  matter: {
    enabled: false,
    discovery_seconds: 5,
    production_attestation: false,
    allow_test_roots: false,
    paa_roots: "",
    cd_roots: "",
    paa_roots_configured: false,
    cd_roots_configured: false,
    thread_credentials_configured: false,
    wifi_credentials_configured: false,
  },
  thread: { enabled: false, scan_seconds: 60, search_seconds: 5 },
  homekit: { enabled: false, pairing_storage: "data/homekit/controller.json" },
  zwave: { enabled: false, serial_port: "/dev/ttyACM0", driver_script: "../zwave-driver/driver.mjs", cache_dir: "data/zwave/cache", security_keys_configured: false },
  shelly: { enabled: false, poll_seconds: 15, timeout_seconds: 8, devices: [] },
  tasmota: { enabled: false, poll_seconds: 10, timeout_seconds: 8, devices: [] },
  esphome: { enabled: false, reconnect_seconds: 5, connect_timeout_seconds: 10, devices: [] },
  wled: { enabled: false, poll_seconds: 30, reconnect_seconds: 5, timeout_seconds: 8, devices: [] },
  hue: { enabled: false, poll_seconds: 60, reconnect_seconds: 5, timeout_seconds: 10, bridges: [] },
  wiz: { enabled: false, discovery_enabled: true, scan_seconds: 60, search_seconds: 3, broadcast_address: "255.255.255.255", poll_seconds: 5, timeout_seconds: 3, devices: [] },
  lifx: { enabled: false, discovery_enabled: true, scan_seconds: 60, search_seconds: 3, broadcast_address: "255.255.255.255", poll_seconds: 5, timeout_seconds: 3, transition_ms: 300, devices: [] },
  google_cast: { enabled: false, scan_seconds: 30, search_seconds: 3 },
  ipp: { enabled: false, discovery_seconds: 300, search_seconds: 4, timeout_seconds: 8, verify_tls: false },
  rpi_power: { enabled: false, poll_seconds: 30 },
  roku: { enabled: false, scan_seconds: 30, search_seconds: 3, timeout_seconds: 5 },
  psn: { enabled: false, npsso_configured: false, poll_seconds: 60, timeout_seconds: 15 },
  upnp: { enabled: false, scan_seconds: 300, search_seconds: 3, timeout_seconds: 5 },
  onvif: { enabled: false, discovery_enabled: true, scan_seconds: 300, search_seconds: 3, poll_seconds: 30, event_pull_seconds: 10, subscription_seconds: 300, timeout_seconds: 15, ffmpeg_path: "ffmpeg", cameras: [] },
  sonos: { enabled: false, scan_seconds: 300, search_seconds: 3, poll_seconds: 5, timeout_seconds: 5 },
  samsung_tv: { enabled: false, discovery_enabled: true, scan_seconds: 30, search_seconds: 3, timeout_seconds: 5, token_storage: "data/samsung-tv-tokens.json", devices: [] },
  snmp: { enabled: false, poll_seconds: 30, timeout_seconds: 5, devices: [] },
  gdacs: { enabled: false, poll_seconds: 360, minimum_alert_level: "orange" },
  github: { enabled: false, owner: "", repository: "", token_configured: false, poll_seconds: 600 },
  smartthings: { enabled: false, access_token_configured: false, poll_seconds: 60, timeout_seconds: 20 },
  switchbot: { enabled: false, token_configured: false, secret_configured: false, poll_seconds: 60, timeout_seconds: 15 },
  tahoma: { enabled: false, host: "", token_configured: false, verify_tls: false, poll_seconds: 60, timeout_seconds: 10 },
  flo: { enabled: false, username: "", password_configured: false, poll_seconds: 60, timeout_seconds: 20 },
  doorbird: { enabled: false, poll_seconds: 30, timeout_seconds: 10, devices: [] },
  tuya: { enabled: false, region: "central_europe", access_id: "", access_secret_configured: false, user_id: "", poll_seconds: 60, timeout_seconds: 20 },
  smart_life: { enabled: false, region: "central_europe", access_id: "", access_secret_configured: false, user_id: "", poll_seconds: 60, timeout_seconds: 20 },
  tp_link: { enabled: false, discovery_enabled: true, scan_seconds: 60, search_seconds: 3, poll_seconds: 10, timeout_seconds: 5, devices: [] },
  reolink: { enabled: false, poll_seconds: 10, timeout_seconds: 10, cameras: [] },
  roborock: { enabled: false, email: "", account_connected: false, poll_seconds: 60, timeout_seconds: 20 },
  ring: { enabled: false, username: "", account_connected: false, poll_seconds: 30, timeout_seconds: 20 },
  nest: { enabled: false, project_id: "", client_id: "", redirect_uri: "", subscription_name: "", client_secret_configured: false, account_connected: false, poll_seconds: 60, event_poll_seconds: 10, timeout_seconds: 20 },
  netatmo: { enabled: false, client_id: "", redirect_uri: "", scopes: "read_thermostat", webhook_url: "", client_secret_configured: false, account_connected: false, webhook_secret_configured: false, poll_seconds: 300, event_poll_seconds: 60, timeout_seconds: 20 },
  nuki: { enabled: false, poll_seconds: 30, timeout_seconds: 10, bridges: [] },
  bosch_shc: { enabled: false, poll_seconds: 300, timeout_seconds: 15, long_poll_seconds: 30, controllers: [] },
  august: { enabled: false, client_id: "", redirect_uri: "", client_secret_configured: false, account_connected: false, poll_seconds: 30, timeout_seconds: 20 },
  yale: { enabled: false, client_id: "", redirect_uri: "", client_secret_configured: false, account_connected: false, poll_seconds: 30, timeout_seconds: 20 },
  tfl: { enabled: false, app_key_configured: false, line_ids: ["victoria", "central", "jubilee"], poll_seconds: 30 },
  rail: { enabled: false, eurostar_enabled: false, sncf_enabled: false, poll_seconds: 30, static_refresh_hours: 12 },
  usgs_earthquakes: { enabled: false, poll_seconds: 60 },
};

function renderWithQuery(node: ReactNode) {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  return render(<QueryClientProvider client={client}><DialogManagerProvider>{node}</DialogManagerProvider></QueryClientProvider>);
}

describe("native integration onboarding", () => {
  afterEach(cleanup);

  beforeEach(() => {
    vi.mocked(api.integrationSettings).mockReset().mockResolvedValue(settings);
    vi.mocked(api.updateIntegrationSettings).mockReset().mockImplementation(async () => settings);
    vi.mocked(api.registerHueBridge).mockReset().mockResolvedValue({ app_key: "hue-app-key", client_key: "hue-client-key" });
    vi.mocked(api.discoverHueBridges).mockReset().mockResolvedValue([]);
    vi.mocked(api.discoverShellyDevices).mockReset().mockResolvedValue([]);
    vi.mocked(api.discoverTpLinkDevices).mockReset().mockResolvedValue([]);
    vi.mocked(api.discoverOnvifCameras).mockReset().mockResolvedValue([]);
    vi.mocked(api.samsungTvDevices).mockReset().mockResolvedValue([]);
    vi.mocked(api.authorizeSamsungTv).mockReset();
    vi.mocked(api.forgetSamsungTvAuthorization).mockReset();
    vi.mocked(api.requestRoborockCode).mockReset();
    vi.mocked(api.completeRoborockLogin).mockReset();
    vi.mocked(api.completeRingLogin).mockReset();
    vi.mocked(api.integrationControllers).mockReset().mockResolvedValue([
      { id: "bluetooth", name: "Bluetooth / BTHome", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "zigbee", name: "Native Zigbee", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "matter", name: "Matter controller", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "thread", name: "Thread network", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "homekit", name: "HomeKit Controller", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "zwave", name: "Z-Wave controller", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "shelly", name: "Shelly", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "tasmota", name: "Tasmota", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "esphome", name: "ESPHome Native API", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "wled", name: "WLED JSON API", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "hue", name: "Philips Hue Bridge", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "wiz", name: "WiZ Local UDP", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "lifx", name: "LIFX LAN", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "google_cast", name: "Google Cast", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "upnp", name: "UPnP / IGD", enabled: false, status: "disabled", detail: "Disabled" },
      { id: "onvif", name: "ONVIF cameras", enabled: false, status: "disabled", detail: "Disabled" },
    ]);
  });

  it("opens a protocol setup sheet from the real-device overview", async () => {
    renderWithQuery(<IntegrationOnboarding />);
    expect(await screen.findByText("Connect real devices")).toBeInTheDocument();
    expect(screen.getByText("0 of 46 enabled")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Configure Bluetooth" }));
    expect(screen.getByRole("dialog", { name: "Set up Bluetooth" })).toBeInTheDocument();
    expect(screen.getByText("1 encrypted BTHome keys · 0 configured GATT devices")).toBeInTheDocument();
  });

  it("explains owner-only setup without making a forbidden settings request", () => {
    renderWithQuery(<IntegrationOnboarding canConfigure={false} />);

    expect(screen.getByText("Device setup is restricted")).toBeInTheDocument();
    expect(screen.getByText(/Only the household owner/)).toBeInTheDocument();
    expect(api.integrationSettings).not.toHaveBeenCalled();
  });

  it("keeps older service responses usable and identifies missing setup data", async () => {
    const outdatedSettings = { ...settings } as Partial<IntegrationSettings>;
    delete outdatedSettings.ring;
    vi.mocked(api.integrationSettings).mockResolvedValueOnce(outdatedSettings as IntegrationSettings);

    renderWithQuery(<IntegrationOnboarding showErrorDetails />);

    expect(await screen.findByText("Haven service update required")).toBeInTheDocument();
    expect(screen.getByText("Missing: ring")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Configure Ring" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Configure Bluetooth" })).toBeEnabled();
  });

  it("configures an encrypted Tapo device without returning its password", async () => {
    renderWithQuery(<TpLinkIntegrationForm settings={settings.tp_link} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Direct TP-Link devices" }));
    await userEvent.click(screen.getByRole("button", { name: "Add your first Kasa or Tapo device" }));
    await userEvent.type(screen.getByLabelText("TP-Link device 1 host"), "192.0.2.42");
    await userEvent.selectOptions(screen.getByLabelText("TP-Link device 1 protocol"), "klap_v2");
    await userEvent.type(screen.getByLabelText("TP-Link device 1 username"), "owner@example.test");
    await userEvent.type(screen.getByLabelText("TP-Link device 1 password"), "private-password");
    await userEvent.click(screen.getByRole("button", { name: "Save TP-Link setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({
      integration: "tp_link",
      enabled: true,
      devices: [expect.objectContaining({ host: "192.0.2.42", protocol: "klap_v2", password: "private-password" })],
    })));
  });

  it("adds an encrypted TP-Link discovery result with its hardware identity", async () => {
    vi.mocked(api.discoverTpLinkDevices).mockResolvedValueOnce([{ id: "aabbccdd", name: "Hall plug", host: "192.0.2.43", model: "P110", protocol: "klap_v2" }]);
    renderWithQuery(<TpLinkIntegrationForm settings={settings.tp_link} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Direct TP-Link devices" }));
    await userEvent.click(await screen.findByRole("button", { name: /Hall plug/ }));
    expect(screen.getByText(/Verified hardware identity/)).toHaveTextContent("aabbccdd");
    expect(screen.getByLabelText("TP-Link device 1 host")).toHaveValue("192.0.2.43");
    expect(screen.getByLabelText("TP-Link device 1 protocol")).toHaveValue("klap_v2");
  });

  it("stores a dedicated local Reolink camera account", async () => {
    renderWithQuery(<ReolinkIntegrationForm settings={settings.reolink} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Direct Reolink cameras" }));
    await userEvent.click(screen.getByRole("button", { name: "Add your first Reolink camera or recorder" }));
    await userEvent.type(screen.getByLabelText("Reolink host 1 address"), "camera.local");
    await userEvent.type(screen.getByLabelText("Reolink host 1 username"), "haven");
    await userEvent.type(screen.getByLabelText("Reolink host 1 password"), "private");
    await userEvent.click(screen.getByRole("button", { name: "Save Reolink setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({ integration: "reolink", enabled: true, cameras: [expect.objectContaining({ host: "camera.local", username: "haven", password: "private" })] })));
  });

  it("connects a Roborock account with an emailed code", async () => {
    const context = { email: "luna@example.test", base_url: "https://euiot.roborock.com", country: "GB", country_code: "44", device_identifier: "device-id" };
    vi.mocked(api.requestRoborockCode).mockResolvedValueOnce(context);
    vi.mocked(api.completeRoborockLogin).mockResolvedValueOnce(settings);
    const onSaved = vi.fn();
    renderWithQuery(<RoborockIntegrationForm settings={settings.roborock} onCancel={vi.fn()} onSaved={onSaved} />);
    await userEvent.type(screen.getByLabelText("Roborock account email"), context.email);
    await userEvent.selectOptions(screen.getByLabelText("Roborock account region"), "eu");
    await userEvent.click(screen.getByRole("button", { name: "Send sign-in code" }));
    await waitFor(() => expect(api.requestRoborockCode).toHaveBeenCalledWith({ email: context.email, region: "eu" }));
    await userEvent.type(await screen.findByLabelText("Roborock sign-in code"), "123456");
    await userEvent.click(screen.getByRole("button", { name: "Connect Roborock" }));
    await waitFor(() => expect(api.completeRoborockLogin).toHaveBeenCalledWith({ context, code: "123456" }));
    expect(onSaved).toHaveBeenCalled();
  });

  it("completes Ring's verification-code challenge without storing the password", async () => {
    vi.mocked(api.completeRingLogin)
      .mockResolvedValueOnce({ two_factor_required: true, hardware_id: "ring-hardware" })
      .mockResolvedValueOnce({ two_factor_required: false, hardware_id: "ring-hardware" });
    const onSaved = vi.fn();
    renderWithQuery(<RingIntegrationForm settings={settings.ring} onCancel={vi.fn()} onSaved={onSaved} />);
    await userEvent.type(screen.getByLabelText("Ring account email"), "luna@example.test");
    await userEvent.type(screen.getByLabelText("Ring account password"), "private-password");
    await userEvent.click(screen.getByRole("button", { name: "Continue with Ring" }));
    await waitFor(() => expect(api.completeRingLogin).toHaveBeenCalledWith({ username: "luna@example.test", password: "private-password", otp_code: null, hardware_id: null }));
    await userEvent.type(await screen.findByLabelText("Ring verification code"), "123456");
    await userEvent.click(screen.getByRole("button", { name: "Verify and connect Ring" }));
    await waitFor(() => expect(api.completeRingLogin).toHaveBeenLastCalledWith({ username: "luna@example.test", password: "private-password", otp_code: "123456", hardware_id: "ring-hardware" }));
    expect(onSaved).toHaveBeenCalled();
  });

  it("configures read-only PlayStation activity without echoing the credential", async () => {
    renderWithQuery(<PsnIntegrationForm settings={settings.psn} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "PlayStation Network activity" }));
    await userEvent.type(screen.getByLabelText("PSN NPSSO credential"), "0123456789abcdef0123456789abcdef");
    await userEvent.click(screen.getByRole("button", { name: "Save PlayStation setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "psn",
      enabled: true,
      npsso: "0123456789abcdef0123456789abcdef",
      poll_seconds: 60,
      timeout_seconds: 15,
    }));
    expect(screen.queryByText("0123456789abcdef0123456789abcdef")).not.toBeInTheDocument();
  });

  it("exposes the existing Samsung TV controller through setup", async () => {
    renderWithQuery(<IntegrationOnboarding />);
    await userEvent.click(await screen.findByRole("button", { name: "Configure Samsung TV" }));
    expect(screen.getByRole("dialog", { name: "Set up Samsung TV" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("checkbox", { name: "Direct Samsung TV control" }));
    await userEvent.click(screen.getByRole("button", { name: "Save Samsung TV setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({
      integration: "samsung_tv",
      enabled: true,
      discovery_enabled: true,
    })));
  });

  it("maps a secure local SNMP agent into typed home capabilities", async () => {
    renderWithQuery(<SnmpIntegrationForm settings={settings.snmp} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Native SNMP devices" }));
    await userEvent.click(screen.getByRole("button", { name: "Add agent" }));
    await userEvent.clear(screen.getByLabelText("SNMP device 1 name"));
    await userEvent.type(screen.getByLabelText("SNMP device 1 name"), "Office UPS");
    await userEvent.type(screen.getByLabelText("SNMP device 1 host"), "ups.local");
    await userEvent.type(screen.getByLabelText("SNMP device 1 community"), "private");
    await userEvent.clear(screen.getByLabelText("SNMP device 1 capability 1 name"));
    await userEvent.type(screen.getByLabelText("SNMP device 1 capability 1 name"), "Load");
    await userEvent.clear(screen.getByLabelText("SNMP device 1 capability 1 kind"));
    await userEvent.type(screen.getByLabelText("SNMP device 1 capability 1 kind"), "load_percentage");
    await userEvent.type(screen.getByLabelText("SNMP device 1 capability 1 OID"), "1.3.6.1.2.1.33.1.4.4.1.5.1");
    await userEvent.click(screen.getByRole("button", { name: "Save SNMP setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({
      integration: "snmp",
      enabled: true,
      devices: [expect.objectContaining({ name: "Office UPS", community: "private", capabilities: [expect.objectContaining({ kind: "load_percentage" })] })],
    })));
  });

  it("enables the native HomeKit controller with local pairing storage", async () => {
    renderWithQuery(<HomeKitIntegrationForm settings={settings.homekit} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: /Native HomeKit Controller/ }));
    await userEvent.click(screen.getByRole("button", { name: "Save HomeKit setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "homekit", enabled: true, pairing_storage: "data/homekit/controller.json" }));
  });

  it("enables the supervised Z-Wave radio without exposing security keys", async () => {
    renderWithQuery(<ZWaveIntegrationForm settings={settings.zwave} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: /Direct Z-Wave controller/ }));
    await userEvent.click(screen.getByRole("button", { name: "Save Z-Wave setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "zwave", enabled: true, serial_port: "/dev/ttyACM0", driver_script: "../zwave-driver/driver.mjs", cache_dir: "data/zwave/cache" }));
    expect(screen.queryByDisplayValue(/^[a-f0-9]{32}$/)).not.toBeInTheDocument();
  });

  it("adds a password-protected local Shelly device", async () => {
    renderWithQuery(<ShellyIntegrationForm settings={settings.shelly} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Native Shelly" }));
    await userEvent.click(screen.getByRole("button", { name: "Add device" }));
    await userEvent.clear(screen.getByLabelText("Shelly 1 name"));
    await userEvent.type(screen.getByLabelText("Shelly 1 name"), "Kitchen relay");
    await userEvent.clear(screen.getByLabelText("Shelly 1 URL"));
    await userEvent.type(screen.getByLabelText("Shelly 1 URL"), "http://10.0.0.42");
    await userEvent.type(screen.getByLabelText("Shelly 1 password"), "local-secret");
    await userEvent.click(screen.getByRole("button", { name: "Save Shelly setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "shelly",
      enabled: true,
      poll_seconds: 15,
      timeout_seconds: 8,
      devices: [{ id: "shelly-1", name: "Kitchen relay", base_url: "http://10.0.0.42", password: "local-secret", verify_tls: true }],
    }));
  });

  it("adds an authenticated local Tasmota module", async () => {
    renderWithQuery(<TasmotaIntegrationForm settings={settings.tasmota} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Direct Tasmota devices" }));
    await userEvent.click(screen.getByRole("button", { name: "Add device" }));
    await userEvent.clear(screen.getByLabelText("Tasmota 1 name"));
    await userEvent.type(screen.getByLabelText("Tasmota 1 name"), "Laundry plug");
    await userEvent.clear(screen.getByLabelText("Tasmota 1 URL"));
    await userEvent.type(screen.getByLabelText("Tasmota 1 URL"), "http://10.0.0.50");
    await userEvent.type(screen.getByLabelText("Tasmota 1 username"), "admin");
    await userEvent.type(screen.getByLabelText("Tasmota 1 password"), "secret");
    await userEvent.click(screen.getByRole("button", { name: "Save Tasmota setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "tasmota", enabled: true, poll_seconds: 10, timeout_seconds: 8,
      devices: [{ id: "tasmota-1", name: "Laundry plug", base_url: "http://10.0.0.50", username: "admin", password: "secret", verify_tls: true }],
    }));
  });

  it("adds an encrypted ESPHome node through the Native API", async () => {
    renderWithQuery(<EspHomeIntegrationForm settings={settings.esphome} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Direct ESPHome Native API" }));
    await userEvent.click(screen.getByRole("button", { name: "Add node" }));
    await userEvent.clear(screen.getByLabelText("ESPHome 1 name"));
    await userEvent.type(screen.getByLabelText("ESPHome 1 name"), "Laundry air");
    await userEvent.type(screen.getByLabelText("ESPHome 1 host"), "laundry-air.local");
    await userEvent.type(screen.getByLabelText("ESPHome 1 encryption key"), "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=");
    await userEvent.click(screen.getByRole("button", { name: "Save ESPHome setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "esphome",
      enabled: true,
      reconnect_seconds: 5,
      connect_timeout_seconds: 10,
      devices: [{ id: "esphome-1", name: "Laundry air", host: "laundry-air.local", port: 6053, encryption_key: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=" }],
    }));
  });

  it("adds a live local WLED controller", async () => {
    renderWithQuery(<WledIntegrationForm settings={settings.wled} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Direct WLED controllers" }));
    await userEvent.click(screen.getByRole("button", { name: "Add controller" }));
    await userEvent.clear(screen.getByLabelText("WLED 1 name"));
    await userEvent.type(screen.getByLabelText("WLED 1 name"), "TV backlight");
    await userEvent.clear(screen.getByLabelText("WLED 1 URL"));
    await userEvent.type(screen.getByLabelText("WLED 1 URL"), "http://wled-tv.local");
    await userEvent.click(screen.getByRole("button", { name: "Save WLED setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "wled",
      enabled: true,
      poll_seconds: 30,
      reconnect_seconds: 5,
      timeout_seconds: 8,
      devices: [{ id: "wled-1", name: "TV backlight", base_url: "http://wled-tv.local", verify_tls: true }],
    }));
  });

  it("registers a Hue bridge through its physical link button", async () => {
    renderWithQuery(<HueIntegrationForm settings={settings.hue} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Native Philips Hue v2 API" }));
    await userEvent.click(screen.getByRole("button", { name: "Add bridge" }));
    await userEvent.clear(screen.getByLabelText("Hue bridge 1 name"));
    await userEvent.type(screen.getByLabelText("Hue bridge 1 name"), "Home bridge");
    await userEvent.clear(screen.getByLabelText("Hue bridge 1 URL"));
    await userEvent.type(screen.getByLabelText("Hue bridge 1 URL"), "https://10.0.0.30");
    await userEvent.click(screen.getByRole("button", { name: "Connect after pressing button" }));
    await waitFor(() => expect(api.registerHueBridge).toHaveBeenCalledWith({ base_url: "https://10.0.0.30", verify_tls: false, timeout_seconds: 10 }));
    await userEvent.click(screen.getByRole("button", { name: "Save Hue setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "hue", enabled: true, poll_seconds: 60, reconnect_seconds: 5, timeout_seconds: 10,
      bridges: [{ id: "hue-1", name: "Home bridge", base_url: "https://10.0.0.30", app_key: "hue-app-key", client_key: "hue-client-key", verify_tls: false }],
    }));
  });

  it("uses an automatically discovered Hue bridge without manual addressing", async () => {
    vi.mocked(api.discoverHueBridges).mockResolvedValueOnce([{ id: "hue-001788fffe123456", name: "Home Hue", base_url: "https://10.0.0.30", model: "BSB002" }]);
    renderWithQuery(<HueIntegrationForm settings={settings.hue} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(await screen.findByRole("button", { name: /Home Hue/ }));
    expect(screen.getByLabelText("Hue bridge 1 URL")).toHaveValue("https://10.0.0.30");
    await userEvent.click(screen.getByRole("button", { name: "Connect after pressing button" }));
    await waitFor(() => expect(api.registerHueBridge).toHaveBeenCalledWith({ base_url: "https://10.0.0.30", verify_tls: false, timeout_seconds: 10 }));
  });

  it("adds a bridge-free local WiZ light", async () => {
    renderWithQuery(<WizIntegrationForm settings={settings.wiz} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Direct WiZ local control" }));
    await userEvent.click(screen.getByRole("button", { name: "Add device" }));
    await userEvent.clear(screen.getByLabelText("WiZ device 1 name"));
    await userEvent.type(screen.getByLabelText("WiZ device 1 name"), "Floor lamp");
    await userEvent.type(screen.getByLabelText("WiZ device 1 host"), "10.0.0.60");
    await userEvent.click(screen.getByRole("button", { name: "Save WiZ setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "wiz", enabled: true, discovery_enabled: true, scan_seconds: 60, search_seconds: 3, broadcast_address: "255.255.255.255", poll_seconds: 5, timeout_seconds: 3,
      devices: [{ id: "wiz-1", name: "Floor lamp", host: "10.0.0.60", port: 38_899 }],
    }));
  });

  it("enables automatic WiZ discovery without a manual device", async () => {
    renderWithQuery(<WizIntegrationForm settings={settings.wiz} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Direct WiZ local control" }));
    await userEvent.click(screen.getByRole("button", { name: "Save WiZ setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "wiz", enabled: true, discovery_enabled: true, scan_seconds: 60, search_seconds: 3, broadcast_address: "255.255.255.255", poll_seconds: 5, timeout_seconds: 3, devices: [],
    }));
  });

  it("enables Bluetooth and active discovery through the config mutation", async () => {
    const onSaved = vi.fn();
    renderWithQuery(<BluetoothIntegrationForm settings={settings.bluetooth} onCancel={vi.fn()} onSaved={onSaved} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Enable Bluetooth" }));
    await userEvent.click(screen.getByRole("checkbox", { name: "Use active device discovery" }));
    await userEvent.click(screen.getByRole("button", { name: "Save Bluetooth setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "bluetooth", enabled: true, adapter: "auto", active_scan: true }));
    expect(onSaved).toHaveBeenCalledOnce();
  });

  it("saves a direct Zigbee coordinator and selected channel", async () => {
    renderWithQuery(<ZigbeeIntegrationForm settings={settings.zigbee} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: /Native Zigbee controller/ }));
    await userEvent.selectOptions(screen.getByLabelText("Zigbee channel"), "20");
    await userEvent.click(screen.getByRole("button", { name: "Save Zigbee setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "zigbee", enabled: true, transport: "tcp://10.0.0.20:6638", channel: 20 }));
  });

  it("requires production roots and saves Matter without returning network secrets", async () => {
    renderWithQuery(<MatterIntegrationForm settings={settings.matter} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: /Native Matter controller/ }));
    expect(screen.getByRole("button", { name: "Save Matter setup" })).toBeDisabled();
    await userEvent.type(screen.getByLabelText("PAA roots directory"), "data/matter/paa-roots");
    await userEvent.type(screen.getByLabelText("CD signing roots directory"), "data/matter/cd-roots");
    await userEvent.click(screen.getByRole("button", { name: "Save Matter setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "matter",
      enabled: true,
      discovery_seconds: 5,
      allow_test_roots: false,
      paa_roots: "data/matter/paa-roots",
      cd_roots: "data/matter/cd-roots",
      thread_dataset_hex: null,
      wifi_ssid: null,
      wifi_password: null,
    }));
  });

  it("adds a native LIFX LAN light with device-side transitions", async () => {
    renderWithQuery(<LifxIntegrationForm settings={settings.lifx} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Native LIFX LAN protocol" }));
    await userEvent.click(screen.getByRole("button", { name: "Add device" }));
    await userEvent.clear(screen.getByLabelText("LIFX light 1 name"));
    await userEvent.type(screen.getByLabelText("LIFX light 1 name"), "Desk glow");
    await userEvent.type(screen.getByLabelText("LIFX light 1 host"), "10.0.0.61");
    await userEvent.type(screen.getByLabelText("LIFX light 1 target"), "d0:73:d5:12:34:56");
    await userEvent.click(screen.getByRole("button", { name: "Save LIFX setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "lifx", enabled: true, discovery_enabled: true, scan_seconds: 60, search_seconds: 3, broadcast_address: "255.255.255.255", poll_seconds: 5, timeout_seconds: 3, transition_ms: 300,
      devices: [{ id: "lifx-1", name: "Desk glow", host: "10.0.0.61", port: 56_700, target: "d0:73:d5:12:34:56", relay_count: null }],
    }));
  });

  it("enables automatic LIFX discovery without manual identity", async () => {
    renderWithQuery(<LifxIntegrationForm settings={settings.lifx} onCancel={vi.fn()} onSaved={vi.fn()} />);
    await userEvent.click(screen.getByRole("checkbox", { name: "Native LIFX LAN protocol" }));
    await userEvent.click(screen.getByRole("button", { name: "Save LIFX setup" }));
    await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({
      integration: "lifx", enabled: true, discovery_enabled: true, scan_seconds: 60, search_seconds: 3, broadcast_address: "255.255.255.255", poll_seconds: 5, timeout_seconds: 3, transition_ms: 300, devices: [],
    }));
  });

});
