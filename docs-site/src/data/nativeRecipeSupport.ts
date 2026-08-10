import recipeCatalogue from "../../../backend/src/integration_recipes.json";
import type { SupportOverride } from "./types";

const providers = [
  ...recipeCatalogue.recipes.map((recipe) => ({
    domain: recipe.domain,
    delivery: "delivery" in recipe ? recipe.delivery : "poll",
  })),
  ...recipeCatalogue.families.flatMap((family) =>
    family.providers.map((provider) => ({
      domain: provider.domain,
      delivery: "delivery" in family ? family.delivery : "poll",
    })),
  ),
];

export const nativeRecipeSupport = Object.fromEntries(
  providers.map((provider) => [
    provider.domain,
    {
      level: "supported",
      summary:
        provider.delivery === "webhook"
          ? "An authenticated hot-reloaded webhook ingests bounded provider events through Haven's typed state, history, automation and realtime pipeline."
          : "A hot-reloaded native API recipe handles provider identity, authentication, bounded polling and protocol-neutral typed sensor extraction.",
      evidence: "SUPPORT.md#native-api-recipe-catalogue",
    },
  ]),
) satisfies Record<string, SupportOverride>;
