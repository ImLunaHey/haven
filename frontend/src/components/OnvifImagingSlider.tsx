import { useEffect, useRef, useState } from "react";
import type { OnvifImagingRange } from "../types";

type Props = {
  disabled: boolean;
  label: string;
  onCommit: (value: number) => void;
  range: OnvifImagingRange;
};

const imagingValueFormatter = new Intl.NumberFormat(undefined, { maximumFractionDigits: 1 });

export default function OnvifImagingSlider({ disabled, label, onCommit, range }: Props) {
  const [draft, setDraft] = useState(range.value);
  const submitted = useRef(range.value);
  useEffect(() => {
    setDraft(range.value);
    submitted.current = range.value;
  }, [range.value]);
  const commit = () => {
    if (draft === submitted.current) return;
    submitted.current = draft;
    onCommit(draft);
  };
  const step = Math.max((range.maximum - range.minimum) / 100, 0.01);

  return <div className="grid gap-2 rounded-lg bg-[var(--surface-muted)] p-3">
    <span className="flex items-center justify-between gap-3 text-[9px]"><b>{label}</b><output className="font-mono text-[var(--text-muted)]">{imagingValueFormatter.format(draft)}</output></span>
    <input aria-label={label} className="h-5 w-full accent-[var(--accent)] disabled:opacity-50" disabled={disabled} max={range.maximum} min={range.minimum} onBlur={commit} onChange={(event) => setDraft(event.currentTarget.valueAsNumber)} onKeyUp={commit} onPointerUp={commit} step={step} type="range" value={draft} />
  </div>;
}
