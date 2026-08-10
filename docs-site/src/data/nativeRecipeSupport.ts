import recipeCatalogue from "../../../backend/src/integration_recipes.json";
import type { SupportOverride } from "./types";

const providers = [
  ...recipeCatalogue.recipes,
  ...recipeCatalogue.families.flatMap((family) => family.providers),
];

export const nativeRecipeSupport = Object.fromEntries(
  providers.map((provider) => [
    provider.domain,
    {
      level: "supported",
      summary:
        "A hot-reloaded native API recipe handles provider identity, authentication, bounded polling and protocol-neutral typed sensor extraction.",
      evidence: "SUPPORT.md#native-api-recipe-catalogue",
    },
  ]),
) satisfies Record<string, SupportOverride>;
