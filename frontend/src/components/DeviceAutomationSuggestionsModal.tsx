import { Check, LoaderCircle, Sparkles, X } from "lucide-react";
import { useEffect, useState } from "react";
import { useDeviceAutomationSuggestionsQuery } from "../queries/useDeviceAutomationSuggestionsQuery";
import { useInstallDeviceAutomationSuggestion } from "../queries/useInstallDeviceAutomationSuggestion";

export default function DeviceAutomationSuggestionsModal({
  deviceId,
  deviceName,
  onClose,
}: {
  deviceId: string;
  deviceName: string;
  onClose: () => void;
}) {
  const suggestions = useDeviceAutomationSuggestionsQuery(deviceId);
  const install = useInstallDeviceAutomationSuggestion();
  const [installed, setInstalled] = useState<string[]>([]);

  useEffect(() => {
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", closeOnEscape);
    return () => {
      document.body.style.overflow = previousOverflow;
      window.removeEventListener("keydown", closeOnEscape);
    };
  }, [onClose]);

  return (
    <div className="fixed inset-0 z-50 grid place-items-center p-4 max-sm:items-end max-sm:p-0" role="presentation">
      <button type="button" className="absolute inset-0 border-0 bg-black/50 backdrop-blur-[2px]" aria-label="Close automation suggestions" onClick={onClose} />
      <section className="relative z-1 max-h-[90vh] w-full max-w-xl overflow-y-auto rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-sm:rounded-b-none" role="dialog" aria-modal="true" aria-labelledby="device-automation-title">
        <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-lg">
          <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[color-mix(in_srgb,var(--success)_13%,transparent)] text-[var(--success)]"><Sparkles className="size-5" /></span>
          <div className="min-w-0 flex-1">
            <h2 id="device-automation-title" className="m-0 truncate text-base font-semibold">Automate {deviceName}</h2>
            <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">Useful routines based on its room and capabilities</p>
          </div>
          <button type="button" className="grid size-8 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} aria-label="Close"><X className="size-4" /></button>
        </header>

        <div className="p-4">
          <p className="m-0 mb-4 text-[11px] leading-relaxed text-[var(--text-muted)]">Haven found ways this device can look after the room on its own. Nothing is installed until you choose it, and every rule remains editable.</p>
          {suggestions.isPending && <div className="flex items-center gap-2 py-8 text-[10px] text-[var(--text-muted)]"><LoaderCircle className="size-3.5 animate-spin" />Finding safe automations…</div>}
          {suggestions.isError && <p role="alert" className="rounded-md bg-red-500/10 px-3 py-2 text-[10px] text-red-500">Suggestions are temporarily unavailable. The device was added successfully and can be automated later.</p>}
          {suggestions.data?.length === 0 && <p className="rounded-lg border border-[var(--separator)] p-5 text-center text-[10px] text-[var(--text-muted)]">There are no safe one-tap routines for this device yet. Haven will offer more as compatible devices join the room.</p>}
          <div className="grid gap-2">
            {suggestions.data?.map((suggestion) => {
              const done = installed.includes(suggestion.key);
              const pending = install.isPending && install.variables?.key === suggestion.key;
              return (
                <article key={suggestion.key} className="flex items-center gap-3 rounded-lg border border-[var(--separator)] p-3 max-sm:items-start">
                  <span className={`mt-0.5 grid size-8 shrink-0 place-items-center rounded-md ${done ? "bg-[color-mix(in_srgb,var(--success)_13%,transparent)] text-[var(--success)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>
                    {done ? <Check className="size-3.5" /> : <Sparkles className="size-3.5" />}
                  </span>
                  <div className="min-w-0 flex-1"><strong className="block text-[11px]">{suggestion.title}</strong><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{suggestion.description}</p><small className="mt-1 block text-[8px] text-[var(--text-muted)]">{suggestion.automation_count} {suggestion.automation_count === 1 ? "rule" : "coordinated rules"}</small></div>
                  <button
                    type="button"
                    aria-label={`Add automation: ${suggestion.title}`}
                    className={`inline-flex h-9 shrink-0 items-center justify-center gap-1.5 rounded-md px-3 text-[10px] font-semibold max-sm:self-center ${done ? "bg-[var(--surface-muted)] text-[var(--success)]" : "bg-[var(--accent)] text-white"}`}
                    disabled={done || install.isPending}
                    onClick={() => install.mutate({ deviceId, key: suggestion.key }, { onSuccess: () => setInstalled((current) => [...current, suggestion.key]) })}
                  >
                    {pending ? <LoaderCircle className="size-3 animate-spin" /> : done ? <Check className="size-3" /> : <Sparkles className="size-3" />}
                    {done ? "Added" : "Add"}
                  </button>
                </article>
              );
            })}
          </div>
          {install.isError && <p role="alert" className="mt-3 rounded-md bg-red-500/10 px-3 py-2 text-[10px] text-red-500">That routine could not be installed. Haven left the existing device state unchanged.</p>}
          <div className="mt-5 flex justify-end"><button type="button" onClick={onClose} className="h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-4 text-xs font-semibold text-[var(--text)]">{installed.length ? "Done" : "Not now"}</button></div>
        </div>
      </section>
    </div>
  );
}
