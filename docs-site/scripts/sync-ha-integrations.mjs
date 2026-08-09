import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

const integrationsUrl = "https://www.home-assistant.io/integrations.json";
const allowedTypes = new Set(["integration", "hub", "device", "helper", "service"]);
const excludedDomains = new Set([
  // Home Assistant deployment machinery is not a home capability or integration Haven can implement.
  "hassio",
]);

const fetchJson = async (url) => {
  const response = await fetch(url, {
    headers: { "User-Agent": "Haven compatibility catalogue" },
  });
  if (!response.ok) {
    throw new Error(`Unable to fetch ${url}: ${response.status} ${response.statusText}`);
  }
  return response.json();
};

const details = await fetchJson(integrationsUrl);

const integrations = Object.entries(details)
  .filter(([domain, detail]) =>
    allowedTypes.has(detail.integration_type) && !excludedDomains.has(domain),
  )
  .map(([domain, detail]) => ({
    domain,
    name: detail.title,
  }))
  .sort((left, right) => left.name.localeCompare(right.name));

const payload = {
  source: integrationsUrl,
  integrations,
};

const outputPath = fileURLToPath(
  new URL("../src/data/homeAssistantIntegrations.json", import.meta.url),
);
await writeFile(outputPath, `${JSON.stringify(payload, null, 2)}\n`, "utf8");
console.log(`Wrote ${integrations.length} integrations to ${outputPath}`);
