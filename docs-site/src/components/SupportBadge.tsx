import type { SupportLevel } from "../data/types";
import { supportLevelLabels } from "../data/supportLevels";

interface SupportBadgeProps {
  level: SupportLevel;
}

const classes: Record<SupportLevel, string> = {
  supported: "border-positive/25 bg-positive-soft text-positive-strong",
  partial: "border-warning/25 bg-warning-soft text-warning-strong",
  recipe: "border-accent/25 bg-selected text-accent",
  protocol: "border-info/25 bg-info-soft text-info-strong",
  unsupported: "border-line bg-surface-raised text-muted",
};

export const SupportBadge = ({ level }: SupportBadgeProps) => (
  <span className={`inline-flex min-h-7 items-center rounded-full border px-2.5 text-xs font-semibold ${classes[level]}`}>
    {supportLevelLabels[level]}
  </span>
);
