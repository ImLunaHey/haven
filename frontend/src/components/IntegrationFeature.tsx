import type { LucideIcon } from "lucide-react";

export default function IntegrationFeature({ icon: Icon, label, detail }: { icon: LucideIcon; label: string; detail: string }) {
  return <div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><Icon className="size-4 shrink-0 text-[var(--accent)]" /><span className="min-w-0"><b className="block text-[10px]">{label}</b><small className="block truncate text-[8px] text-[var(--text-muted)]">{detail}</small></span></div>;
}
