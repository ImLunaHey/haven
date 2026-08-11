import source from "../data/homeAssistantIntegrations.json";
import { integrationCatalogue } from "../data/catalogue";
import { nativeRecipeSupport } from "../data/nativeRecipeSupport";
import { supportOverrides } from "../data/supportOverrides";
import recipeCatalogue from "../../../backend/src/integration_recipes.json";
import { describe, expect, it } from "vitest";

describe("integration catalogue", () => {
  it("keeps all named integrations without installation statistics", () => {
    expect(source.integrations.length).toBeGreaterThan(1000);
    for (const integration of source.integrations) {
      expect(Object.keys(integration).sort()).toEqual(["domain", "name"]);
    }
    expect(JSON.stringify(source)).not.toMatch(/installations|percentage|popularity|ranking/i);
    expect(source.integrations.some(({ domain }) => domain === "hassio")).toBe(false);
  });

  it("only applies support overrides to upstream domains", () => {
    const upstreamDomains = new Set(source.integrations.map((integration) => integration.domain));
    for (const domain of Object.keys(supportOverrides)) {
      expect(upstreamDomains.has(domain), `${domain} is not in the upstream catalogue`).toBe(true);
    }
  });

  it("keeps native, partial, recipe and protocol claims distinct", () => {
    expect(integrationCatalogue.find(({ domain }) => domain === "jellyfin")?.level).toBe("supported");
    expect(integrationCatalogue.find(({ domain }) => domain === "apple_tv")?.level).toBe("partial");
    expect(integrationCatalogue.find(({ domain }) => domain === "zwave_js")?.level).toBe("partial");
    expect(integrationCatalogue.find(({ domain }) => domain === "transmission")?.level).toBe(
      "partial",
    );
    expect(integrationCatalogue.find(({ domain }) => domain === "leviton_z_wave")?.level).toBe(
      "protocol",
    );
    expect(integrationCatalogue.find(({ domain }) => domain === "pilight")?.level).toBe(
      "unsupported",
    );
  });

  it("does not call read-only monitors or outbound-only routes fully supported", () => {
    for (const domain of ["sonarr", "met", "tibber", "discord", "telegram_bot"]) {
      const integration = integrationCatalogue.find((candidate) => candidate.domain === domain);
      expect(integration?.level, domain).toBe("partial");
      expect(integration?.supportSummary, domain).toMatch(/not complete/i);
    }
  });

  it("never promotes generic recipe coverage to supported", () => {
    const recipeCount =
      recipeCatalogue.recipes.length +
      recipeCatalogue.families.reduce((count, family) => count + family.providers.length, 0);
    const providerSpecificDomains = recipeCatalogue.recipes.map(({ domain }) => domain);
    const genericRecipeDomains = recipeCatalogue.families.flatMap((family) =>
      family.providers.map(({ domain }) => domain),
    );
    const recipeDomains = [...providerSpecificDomains, ...genericRecipeDomains];
    expect(recipeCount).toBeGreaterThanOrEqual(100);
    for (const domain of genericRecipeDomains) {
      const override = Object.entries(nativeRecipeSupport).find(([candidate]) => candidate === domain)?.[1];
      expect(override?.level, domain).toBe("recipe");
    }
    for (const domain of providerSpecificDomains) {
      const override = Object.entries(nativeRecipeSupport).find(([candidate]) => candidate === domain)?.[1];
      expect(override?.level, domain).toBe("partial");
    }
    const internalDomains = new Set([
      "analytics",
      "analytics_insights",
      "api",
      "auth",
      "cloud",
      "config",
      "default_config",
      "diagnostics",
      "frontend",
      "hassio",
      "homeassistant",
      "http",
      "ios",
      "mobile_app",
      "onboarding",
      "persistent_notification",
      "repairs",
      "system_health",
      "websocket_api",
    ]);
    expect(recipeDomains.filter((domain) => internalDomains.has(domain))).toEqual([]);
  });
});
