import {
  Bell,
  Code2,
  Cog,
  House,
  Palette,
  Unplug,
  type LucideIcon,
} from "lucide-react";
import type { SettingsSection } from "../settingsSections";

const sections: Array<{
  id: SettingsSection;
  label: string;
  description: string;
  icon: LucideIcon;
}> = [
  { id: "devices", label: "Devices", description: "Connections and pairing", icon: Unplug },
  { id: "household", label: "Household", description: "People and access", icon: House },
  { id: "notifications", label: "Notifications", description: "Delivery and quiet time", icon: Bell },
  { id: "appearance", label: "Appearance", description: "Theme and language", icon: Palette },
  { id: "system", label: "System", description: "Health, privacy and backup", icon: Cog },
  { id: "developer", label: "Developer", description: "Test devices and diagnostics", icon: Code2 },
];

export default function SettingsSectionNav({
  active,
  onChange,
}: {
  active: SettingsSection;
  onChange: (section: SettingsSection) => void;
}) {
  return (
    <nav
      aria-label="Settings sections"
      className="mb-5 grid grid-cols-6 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-xl:grid-cols-3 max-sm:grid-cols-2"
    >
      {sections.map(({ id, label, description, icon: Icon }) => (
        <button
          aria-current={active === id ? "page" : undefined}
          className={`flex min-w-0 items-center gap-3 border-0 border-r border-[var(--separator)] bg-transparent p-3 text-left transition last:border-r-0 hover:bg-[var(--surface-muted)] max-xl:border-b max-xl:[&:nth-child(3n)]:border-r-0 max-xl:[&:nth-child(n+4)]:border-b-0 max-sm:[&:nth-child(3n)]:border-r max-sm:[&:nth-child(even)]:border-r-0 max-sm:[&:nth-child(n+4)]:border-b max-sm:[&:nth-child(n+5)]:border-b-0 ${active === id ? "bg-[var(--accent-soft)]! text-[var(--accent)]" : "text-[var(--text)]"}`}
          key={id}
          onClick={() => onChange(id)}
          type="button"
        >
          <span className={`grid size-8 shrink-0 place-items-center rounded-md ${active === id ? "bg-[var(--accent)] text-white" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>
            <Icon className="size-3.5" />
          </span>
          <span className="min-w-0">
            <b className="block truncate text-[11px]">{label}</b>
            <small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)] max-sm:hidden">{description}</small>
          </span>
        </button>
      ))}
    </nav>
  );
}
