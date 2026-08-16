import type {
  AppleTvControllerState,
  AppleTvForgetInput,
  AppleTvPairFinishInput,
  AppleTvPairFinishResult,
  AppleTvPairStartInput,
  AppleTvPairStartResult,
  BoschShcControllerCandidate,
  BoschShcPairingInput,
  CreateZigbeeNetworkInput,
  HomeKitControllerStatus,
  HomeKitPairInput,
  HueBridgeCandidate,
  HueRegistrationInput,
  HueRegistrationResult,
  IntegrationControllerStatus,
  IntegrationSettings,
  MatterCommissionableNode,
  MatterCommissioningStatus,
  MatterCommissionInput,
  NestAuthorizationResult,
  NetatmoAuthorizationResult,
  NukiAuthorizationInput,
  NukiAuthorizationResult,
  NukiBridgeCandidate,
  PsnOverview,
  RestoreZWaveNetworkInput,
  RoborockCodeRequest,
  RoborockLoginContext,
  RoborockLoginInput,
  RingLoginInput,
  RingLoginResult,
  SamsungTvAuthorizationInput,
  SamsungTvDeviceSummary,
  ShellyCandidate,
  StartZigbeeCommissioningInput,
  ThreadNetworkStatus,
  TpLinkCandidate,
  UpdateIntegrationSettingsInput,
  ZigbeeBackupStatus,
  ZigbeeCommissioningStatus,
  ZigbeeOtaStatus,
  ZWaveBackupStatus,
  ZWaveControllerStatus,
  ZWaveNetworkBackup,
  ZWaveOperationInput,
  YaleXsAuthorizationResult,
} from "../types";
import { request, requestStatus } from "./request";

export const integrationsApi = {
  integrationControllers: () =>
    request<IntegrationControllerStatus[]>("/api/integrations/controllers"),
  psnOverview: () => request<PsnOverview | null>("/api/integrations/psn"),
  integrationSettings: () =>
    request<IntegrationSettings>("/api/integrations/settings"),
  appleTvController: () =>
    request<AppleTvControllerState>("/api/integrations/apple-tv"),
  startAppleTvPairing: (input: AppleTvPairStartInput) =>
    request<AppleTvPairStartResult>("/api/integrations/apple-tv/pair/start", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  finishAppleTvPairing: (input: AppleTvPairFinishInput) =>
    request<AppleTvPairFinishResult>(
      "/api/integrations/apple-tv/pair/finish",
      {
        method: "POST",
        body: JSON.stringify(input),
      },
    ),
  forgetAppleTv: (input: AppleTvForgetInput) =>
    requestStatus("/api/integrations/apple-tv/forget", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  samsungTvDevices: () =>
    request<SamsungTvDeviceSummary[]>("/api/integrations/samsung-tv"),
  authorizeSamsungTv: (input: SamsungTvAuthorizationInput) =>
    request<SamsungTvDeviceSummary>(
      "/api/integrations/samsung-tv/authorize",
      {
        method: "POST",
        body: JSON.stringify(input),
      },
    ),
  forgetSamsungTvAuthorization: (input: SamsungTvAuthorizationInput) =>
    request<SamsungTvDeviceSummary>("/api/integrations/samsung-tv/forget", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateIntegrationSettings: (input: UpdateIntegrationSettingsInput) =>
    request<IntegrationSettings>("/api/integrations/settings", {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  registerHueBridge: (input: HueRegistrationInput) =>
    request<HueRegistrationResult>("/api/integrations/hue/register", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  discoverHueBridges: () =>
    request<HueBridgeCandidate[]>("/api/integrations/hue/discover"),
  discoverNukiBridges: () =>
    request<NukiBridgeCandidate[]>("/api/integrations/nuki/discover"),
  authorizeNukiBridge: (input: NukiAuthorizationInput) =>
    request<NukiAuthorizationResult>("/api/integrations/nuki/authorize", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  discoverBoschShcControllers: () =>
    request<BoschShcControllerCandidate[]>("/api/integrations/bosch-shc/discover"),
  pairBoschShcController: (input: BoschShcPairingInput) =>
    request<IntegrationSettings>("/api/integrations/bosch-shc/pair", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  discoverShellyDevices: () =>
    request<ShellyCandidate[]>("/api/integrations/shelly/discover"),
  discoverTpLinkDevices: () =>
    request<TpLinkCandidate[]>("/api/integrations/tp-link/discover"),
  requestRoborockCode: (input: RoborockCodeRequest) =>
    request<RoborockLoginContext>("/api/integrations/roborock/request-code", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  completeRoborockLogin: (input: RoborockLoginInput) =>
    request<IntegrationSettings>("/api/integrations/roborock/login", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  completeRingLogin: (input: RingLoginInput) =>
    request<RingLoginResult>("/api/integrations/ring/login", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  startNestAuthorization: () =>
    request<NestAuthorizationResult>("/api/integrations/nest/oauth/start", {
      method: "POST",
    }),
  startNetatmoAuthorization: () =>
    request<NetatmoAuthorizationResult>("/api/integrations/netatmo/oauth/start", { method: "POST" }),
  startYaleXsAuthorization: (brand: "august" | "yale") =>
    request<YaleXsAuthorizationResult>(`/api/integrations/${brand}/oauth/start`, { method: "POST" }),
  matterCommissioning: () =>
    request<MatterCommissioningStatus>(
      "/api/integrations/matter/commissioning",
    ),
  discoverMatterDevices: () =>
    request<MatterCommissionableNode[]>("/api/integrations/matter/discovery"),
  threadNetwork: () =>
    request<ThreadNetworkStatus>("/api/integrations/thread"),
  commissionMatterDevice: (input: MatterCommissionInput) =>
    request<MatterCommissioningStatus>(
      "/api/integrations/matter/commissioning",
      {
        method: "POST",
        body: JSON.stringify(input),
      },
    ),
  homeKitController: () =>
    request<HomeKitControllerStatus>("/api/integrations/homekit"),
  discoverHomeKit: () =>
    request<HomeKitControllerStatus>("/api/integrations/homekit", {
      method: "POST",
    }),
  pairHomeKit: (input: HomeKitPairInput) =>
    request<HomeKitControllerStatus>("/api/integrations/homekit/pair", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  zWaveController: () =>
    request<ZWaveControllerStatus>("/api/integrations/zwave"),
  operateZWave: (input: ZWaveOperationInput) =>
    request<ZWaveControllerStatus>("/api/integrations/zwave", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  zWaveBackupStatus: () =>
    request<ZWaveBackupStatus>("/api/integrations/zwave/backup"),
  createZWaveBackup: () =>
    request<ZWaveBackupStatus>("/api/integrations/zwave/backup", {
      method: "POST",
    }),
  exportZWaveBackup: async () => {
    const backup = await request<ZWaveNetworkBackup>(
      "/api/integrations/zwave/backup/export",
    );
    return new Blob([JSON.stringify(backup, null, 2)], {
      type: "application/json",
    });
  },
  restoreZWaveBackup: async (file: File) => {
    const backup = JSON.parse(await file.text()) as ZWaveNetworkBackup;
    const input: RestoreZWaveNetworkInput = {
      confirmation: "RESTORE Z-WAVE NETWORK",
      backup,
    };
    return request<ZWaveControllerStatus>("/api/integrations/zwave/backup", {
      method: "PUT",
      body: JSON.stringify(input),
    });
  },
  zigbeeCommissioning: () =>
    request<ZigbeeCommissioningStatus>(
      "/api/integrations/zigbee/commissioning",
    ),
  startZigbeeCommissioning: (input: StartZigbeeCommissioningInput) =>
    request<ZigbeeCommissioningStatus>(
      "/api/integrations/zigbee/commissioning",
      {
        method: "POST",
        body: JSON.stringify(input),
      },
    ),
  stopZigbeeCommissioning: () =>
    request<ZigbeeCommissioningStatus>(
      "/api/integrations/zigbee/commissioning",
      { method: "DELETE" },
    ),
  createZigbeeNetwork: (input: CreateZigbeeNetworkInput) =>
    request<ZigbeeCommissioningStatus>("/api/integrations/zigbee/network", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  zigbeeBackupStatus: () =>
    request<ZigbeeBackupStatus>("/api/integrations/zigbee/backup"),
  exportZigbeeBackup: async () => {
    const response = await fetch("/api/integrations/zigbee/backup/export");
    if (!response.ok) throw new Error(`Request failed (${response.status})`);
    return response.blob();
  },
  restoreZigbeeNetwork: async (file: File) => {
    const backup: unknown = JSON.parse(await file.text());
    return request<ZigbeeCommissioningStatus>(
      "/api/integrations/zigbee/backup",
      {
        method: "POST",
        body: JSON.stringify({
          confirmation: "RESTORE ZIGBEE NETWORK",
          backup,
        }),
      },
    );
  },
  zigbeeOtaStatus: (deviceId: string) =>
    request<ZigbeeOtaStatus>(`/api/devices/${deviceId}/firmware`),
  startZigbeeOta: async (deviceId: string, file: File) => {
    const response = await fetch(`/api/devices/${deviceId}/firmware`, {
      method: "POST",
      headers: { "content-type": "application/octet-stream" },
      body: file,
    });
    if (!response.ok) throw new Error(`Request failed (${response.status})`);
    return response.json() as Promise<ZigbeeOtaStatus>;
  },
  cancelZigbeeOta: (deviceId: string) =>
    request<ZigbeeOtaStatus>(`/api/devices/${deviceId}/firmware`, {
      method: "DELETE",
    }),
};
