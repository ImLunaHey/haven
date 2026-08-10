import recipeCatalogue from "../../../backend/src/integration_recipes.json";
import type { SupportOverride } from "./types";

const providers = [
  ...recipeCatalogue.recipes.map((recipe) => ({
    domain: recipe.domain,
    delivery: "delivery" in recipe ? recipe.delivery : "poll",
    providerSpecific: true,
  })),
  ...recipeCatalogue.families.flatMap((family) =>
    family.providers.map((provider) => ({
      domain: provider.domain,
      delivery: "delivery" in family ? family.delivery : "poll",
      providerSpecific: false,
    })),
  ),
];

export const nativeRecipeSupport = Object.fromEntries(
  providers.map((provider) => [
    provider.domain,
    {
      level: provider.providerSpecific ? "partial" : "recipe",
      summary:
        provider.providerSpecific
          ? "A provider-specific endpoint, authentication shape and typed state mapping are implemented. Setup, discovery, the complete command surface and real-system verification remain incomplete."
          : provider.delivery === "webhook"
          ? "Recipe-ready: a configurable authenticated webhook can ingest bounded events through Haven's typed pipeline. Provider-specific setup, schemas, commands and verification are not implemented yet."
          : "Recipe-ready: Haven can poll a configured HTTP resource and extract typed state. Provider-specific discovery, authentication flows, endpoint schemas, commands and verification are not implemented yet.",
      evidence: "SUPPORT.md#native-api-recipe-catalogue",
    },
  ]),
) satisfies Record<string, SupportOverride>;
