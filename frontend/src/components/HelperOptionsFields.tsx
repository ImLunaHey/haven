import type { VirtualDeviceTemplate } from "../types";
import type { HelperDraft } from "../helperOptions";

export default function HelperOptionsFields({
  template,
  value,
  onChange,
  fieldClass,
  capabilityOptions = [],
}: {
  template: VirtualDeviceTemplate;
  value: HelperDraft;
  onChange: (value: HelperDraft) => void;
  fieldClass: string;
  capabilityOptions?: { id: string; label: string }[];
}) {
  const set = <K extends keyof HelperDraft>(key: K, next: HelperDraft[K]) =>
    onChange({ ...value, [key]: next });
  if (template === "input_boolean") {
    return <label className="flex items-center gap-2 text-[10px] font-medium"><input type="checkbox" checked={value.initialBoolean} onChange={(event) => set("initialBoolean", event.target.checked)} />Initially on</label>;
  }
  if (template === "input_number" || template === "counter") {
    return <div className="grid grid-cols-4 gap-2 max-sm:grid-cols-2">
      {[['Minimum', 'minimum'], ['Maximum', 'maximum'], ['Step', 'step'], ['Initial', 'initialNumber']].map(([label, key]) => <label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]" key={key}>{label}<input className={fieldClass} type="number" value={value[key as keyof HelperDraft] as string} onChange={(event) => set(key as 'minimum', event.target.value)} /></label>)}
      <label className="col-span-4 grid gap-1 text-[10px] font-medium text-[var(--text-muted)] max-sm:col-span-2">Unit <span className="font-normal">optional</span><input className={fieldClass} maxLength={24} value={value.unit} onChange={(event) => set("unit", event.target.value)} /></label>
    </div>;
  }
  if (template === "input_datetime") {
    const type = value.hasDate && value.hasTime ? "datetime-local" : value.hasDate ? "date" : "time";
    return <div className="grid gap-2"><div className="flex gap-4"><label className="flex items-center gap-2 text-[10px] font-medium"><input type="checkbox" checked={value.hasDate} onChange={(event) => set("hasDate", event.target.checked)} />Date</label><label className="flex items-center gap-2 text-[10px] font-medium"><input type="checkbox" checked={value.hasTime} onChange={(event) => set("hasTime", event.target.checked)} />Time</label></div><label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Initial <span className="font-normal">optional</span><input className={fieldClass} type={type} value={value.initialText} onChange={(event) => set("initialText", event.target.value)} /></label></div>;
  }
  if (template === "input_select") {
    return <div className="grid gap-2"><label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Options <span className="font-normal">comma separated</span><input className={fieldClass} value={value.options} onChange={(event) => set("options", event.target.value)} /></label><label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Initial option <span className="font-normal">optional</span><input className={fieldClass} value={value.initialText} onChange={(event) => set("initialText", event.target.value)} /></label></div>;
  }
  if (template === "input_text") {
    return <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1"><label className="col-span-2 grid gap-1 text-[10px] font-medium text-[var(--text-muted)] max-sm:col-span-1">Initial text<input className={fieldClass} value={value.initialText} onChange={(event) => set("initialText", event.target.value)} /></label><label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Minimum length<input className={fieldClass} type="number" min="0" value={value.minimumLength} onChange={(event) => set("minimumLength", event.target.value)} /></label><label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Maximum length<input className={fieldClass} type="number" min="0" max="1024" value={value.maximumLength} onChange={(event) => set("maximumLength", event.target.value)} /></label><label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Validation pattern <span className="font-normal">optional regex</span><input className={fieldClass} value={value.pattern} onChange={(event) => set("pattern", event.target.value)} /></label><label className="flex items-end gap-2 pb-3 text-[10px] font-medium"><input type="checkbox" checked={value.password} onChange={(event) => set("password", event.target.checked)} />Hide entered text</label></div>;
  }
  if (template === "input_button") {
    return <p className="m-0 rounded-md bg-[var(--surface-muted)] p-3 text-[10px] text-[var(--text-muted)]">Each press emits a fresh event that can trigger an automation.</p>;
  }
  if (["threshold", "min_max", "derivative", "integral", "statistics", "filter", "trend"].includes(template)) {
    const multiple = template === "min_max";
    const modes = template === "min_max"
      ? ["min", "max", "mean", "median", "sum", "range"]
      : template === "statistics"
        ? ["min", "max", "mean", "median", "sum", "range", "change", "count", "standard_deviation"]
        : template === "integral" ? ["seconds", "minutes", "hours", "days"] : [];
    return <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1">
      <label className="col-span-2 grid gap-1 text-[10px] font-medium text-[var(--text-muted)] max-sm:col-span-1">Source{multiple ? "s" : ""}
        <select aria-label="Helper sources" className={`${fieldClass} ${multiple ? "min-h-24 py-2" : ""}`} multiple={multiple} value={multiple ? value.sourceCapabilityIds : value.sourceCapabilityIds[0] ?? ""} onChange={(event) => set("sourceCapabilityIds", Array.from(event.target.selectedOptions, (option) => option.value))}>
          {capabilityOptions.map((option) => <option key={option.id} value={option.id}>{option.label}</option>)}
        </select>
      </label>
      {modes.length > 0 && <label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Mode<select className={fieldClass} value={value.mode} onChange={(event) => set("mode", event.target.value)}>{modes.map((mode) => <option key={mode} value={mode}>{mode.replaceAll("_", " ")}</option>)}</select></label>}
      {template === "threshold" && <><label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Above <span className="font-normal">optional</span><input className={fieldClass} type="number" value={value.lower} onChange={(event) => set("lower", event.target.value)} /></label><label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Below <span className="font-normal">optional</span><input className={fieldClass} type="number" value={value.upper} onChange={(event) => set("upper", event.target.value)} /></label></>}
      {!["threshold", "min_max"].includes(template) && <label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Sample window<input className={fieldClass} min="2" max="10000" type="number" value={value.window} onChange={(event) => set("window", event.target.value)} /></label>}
      {template === "trend" && <label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Slope above<input className={fieldClass} type="number" value={value.upper} onChange={(event) => set("upper", event.target.value)} /></label>}
      {!['threshold', 'trend'].includes(template) && <label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">Unit <span className="font-normal">optional</span><input className={fieldClass} maxLength={24} value={value.unit} onChange={(event) => set("unit", event.target.value)} /></label>}
    </div>;
  }
  return null;
}
