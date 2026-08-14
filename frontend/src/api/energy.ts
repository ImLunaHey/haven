import type {
  EnergyForecast,
  EnergyMeterDetail,
  EnergyMeterTopology,
  EnergyOverview,
  EnergyTariff,
  EnergyTariffProvider,
  EnergyTariffSettings,
  UpdateEnergyMeterLinksInput,
  UpdateEnergyMeterSetupInput,
  UpdateEnergyTariffInput,
} from "../types";
import { request } from "./request";

export const energyApi = {
  energy: () => request<EnergyOverview>("/api/energy"),
  energyMeterTopology: () => request<EnergyMeterTopology>("/api/energy/meters"),
  energyMeterDetail: (id: string, range: "24h" | "7d" | "30d") =>
    request<EnergyMeterDetail>(
      `/api/energy/meters/${encodeURIComponent(id)}?range=${range}`,
    ),
  updateEnergyMeterTopology: (input: UpdateEnergyMeterLinksInput) =>
    request<EnergyMeterTopology>("/api/energy/meters", {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  setupEnergyMeter: (id: string, input: UpdateEnergyMeterSetupInput) =>
    request<EnergyMeterTopology>(
      `/api/energy/meters/${encodeURIComponent(id)}/setup`,
      {
        method: "PUT",
        body: JSON.stringify(input),
      },
    ),
  energyForecast: () => request<EnergyForecast>("/api/energy/forecast"),
  energyTariffSettings: () =>
    request<EnergyTariffSettings>("/api/energy/settings"),
  energyTariff: () => request<EnergyTariff>("/api/energy/tariff"),
  energyTariffProviders: () =>
    request<EnergyTariffProvider[]>("/api/energy/providers"),
  updateEnergyTariffSettings: (input: UpdateEnergyTariffInput) =>
    request<EnergyTariffSettings>("/api/energy/settings", {
      method: "PUT",
      body: JSON.stringify(input),
    }),
};
