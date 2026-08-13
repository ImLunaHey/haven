export type SettingsSection =
  | "devices"
  | "household"
  | "notifications"
  | "appearance"
  | "system"
  | "developer";

const settingsSections: SettingsSection[] = [
  "devices",
  "household",
  "notifications",
  "appearance",
  "system",
  "developer",
];

export function settingsSectionFromHash(hash: string): SettingsSection {
  const value = hash.replace(/^#/, "");
  if (value === "virtual-devices") return "developer";
  return settingsSections.includes(value as SettingsSection) ? value as SettingsSection : "devices";
}
