export type SupportLevel =
  | "supported"
  | "partial"
  | "recipe"
  | "protocol"
  | "unsupported";

export interface HomeAssistantIntegration {
  domain: string;
  name: string;
}

export interface IntegrationCatalogueSource {
  source: string;
  integrations: HomeAssistantIntegration[];
}

export interface SupportOverride {
  level: Exclude<SupportLevel, "unsupported">;
  summary: string;
  evidence?: string;
}

export interface IntegrationCompatibility extends HomeAssistantIntegration {
  level: SupportLevel;
  supportSummary: string;
  evidence?: string;
}
