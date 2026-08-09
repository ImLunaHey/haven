import type { IntegrationCompatibility } from "../data/types";

export const integrationFixture = (
  overrides: Partial<IntegrationCompatibility> = {},
): IntegrationCompatibility => ({
  domain: "test_device",
  name: "Test Device",
  level: "supported",
  supportSummary: "This integration is verified for tests.",
  evidence: "SUPPORT.md",
  ...overrides,
});
