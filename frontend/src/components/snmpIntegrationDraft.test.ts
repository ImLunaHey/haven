import { describe, expect, it } from "vitest";
import { inputFromDraft, newSnmpDevice, validSnmpDevice } from "./snmpIntegrationDraft";

describe("SNMP integration drafts", () => {
  it("removes v3-only credentials from community requests", () => {
    const input = inputFromDraft({
      ...newSnmpDevice(1),
      host: "ups.local",
      community: "public",
      username: "stale",
      auth_protocol: "sha256",
      auth_password: "stale-secret",
      privacy_protocol: "aes128",
      privacy_password: "stale-private",
      context_name: "stale-context",
    });

    expect(input).toMatchObject({
      community: "public",
      username: "",
      auth_protocol: null,
      auth_password: null,
      privacy_protocol: null,
      privacy_password: null,
      context_name: "",
    });
  });

  it("requires credentials, an address, and at least one mapped OID", () => {
    const device = newSnmpDevice(1);
    expect(validSnmpDevice(device)).toBe(false);
    expect(validSnmpDevice({
      ...device,
      host: "ups.local",
      community: "public",
      capabilities: [{ ...device.capabilities[0], oid: "1.3.6.1.2.1.1.3.0" }],
    })).toBe(true);
  });
});
