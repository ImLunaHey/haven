import catalogueSource from "./homeAssistantIntegrations.json";
import { supportOverrides } from "./supportOverrides";
import type {
  IntegrationCatalogueSource,
  IntegrationCompatibility,
  SupportLevel,
} from "./types";

const source = catalogueSource as IntegrationCatalogueSource;

export const integrationSourceUrl = source.source;

export const integrationCatalogue: IntegrationCompatibility[] = source.integrations.map(
  (integration) => {
    const override = supportOverrides[integration.domain as keyof typeof supportOverrides];
    return {
      ...integration,
      level: (override?.level ?? "unsupported") as SupportLevel,
      supportSummary:
        override?.summary ??
        "Haven does not currently provide this named integration or a verified direct transport for it.",
      evidence: override && "evidence" in override ? override.evidence : undefined,
    };
  },
);
