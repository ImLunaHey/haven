import { Check, KeyRound, LoaderCircle, Plus, RadioTower, Search, ShieldAlert, Trash2 } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useBoschShcDiscoveryQuery } from "../queries/useBoschShcDiscoveryQuery";
import { usePairBoschShcController } from "../queries/usePairBoschShcController";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { BoschShcControllerCandidate, IntegrationSettings } from "../types";

type Settings = IntegrationSettings["bosch_shc"];
type Draft = { id: string; name: string; host: string; system_password: string };
const field = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";
const blank = (number: number): Draft => ({ id: `bosch-${number}`, name: `Bosch controller ${number}`, host: "", system_password: "" });

export default function BoschShcIntegrationForm({ settings, onCancel, onSaved }: {
  settings: Settings;
  onCancel: () => void;
  onSaved: () => void;
}) {
  const update = useUpdateIntegrationSettings();
  const pairing = usePairBoschShcController();
  const discovery = useBoschShcDiscoveryQuery();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const [longPollSeconds, setLongPollSeconds] = useState(settings.long_poll_seconds);
  const [controllers, setControllers] = useState(settings.controllers);
  const [draft, setDraft] = useState<Draft | null>(null);

  const addCandidate = (candidate: BoschShcControllerCandidate) => {
    if (!controllers.some((controller) => controller.host === candidate.host)) setDraft({ ...candidate, system_password: "" });
  };
  const pair = () => {
    if (!draft) return;
    pairing.mutate({ ...draft, id: draft.id.trim(), name: draft.name.trim(), host: draft.host.trim() }, {
      onSuccess: (next) => {
        setControllers(next.bosch_shc.controllers);
        setEnabled(true);
        setDraft(null);
      },
    });
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "bosch_shc",
      enabled,
      poll_seconds: pollSeconds,
      timeout_seconds: timeoutSeconds,
      long_poll_seconds: longPollSeconds,
      controllers: controllers.map(({ id, name, host }) => ({ id: id.trim(), name: name.trim(), host: host.trim() })),
    }, { onSuccess: onSaved });
  };
  const ready = draft && draft.id.trim() && draft.name.trim() && /^[0-9a-fA-F:.]+$/.test(draft.host.trim()) && draft.system_password;

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
      <span className="grid size-10 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><RadioTower className="size-4.5" /></span>
      <span className="min-w-0 flex-1"><b className="block text-xs">Direct Bosch controller access</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Local heating, covers, sensors, alarms, sirens, switches and energy without a cloud account.</small></span>
      <input aria-label="Direct Bosch controller access" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" />
      <span aria-hidden="true" className="relative h-6 w-10 rounded-full bg-[var(--separator-strong)] peer-checked:bg-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:transition-transform peer-checked:after:translate-x-4" />
    </label>
    <div className="flex gap-3 rounded-xl border border-[var(--separator)] bg-[var(--accent-soft)] p-4 text-[10px] leading-relaxed text-[var(--text-muted)]"><ShieldAlert className="mt-0.5 size-4 shrink-0 text-[var(--accent)]" /><p className="m-0"><b className="text-[var(--text)]">Safety controls stay protected.</b> Alarm and water-alarm actions require protected-command confirmation. Outdoor siren activation is observed but not writable.</p></div>

    <section className="grid gap-3">
      <div className="flex items-center justify-between gap-3"><div><h3 className="m-0 text-xs font-semibold">Paired controllers</h3><p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Generated client keys stay in Haven’s backend configuration.</p></div><div className="flex gap-2"><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-3 text-[10px] font-semibold disabled:opacity-50" disabled={discovery.isFetching} onClick={() => void discovery.refetch()} type="button">{discovery.isFetching ? <LoaderCircle className="size-3.5 animate-spin" /> : <Search className="size-3.5" />}Find controllers</button><button className="inline-flex min-h-9 items-center gap-1.5 rounded-lg border border-[var(--separator)] px-3 text-[10px] font-semibold" onClick={() => setDraft(blank(controllers.length + 1))} type="button"><Plus className="size-3.5" />Manual setup</button></div></div>
      {discovery.data && <div className="grid gap-2 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3">{discovery.data.length === 0 ? <p className="m-0 text-[10px] font-semibold">No Bosch controllers found by mDNS.</p> : discovery.data.map((candidate) => {
        const paired = controllers.some((controller) => controller.host === candidate.host);
        return <button aria-label={`Pair ${candidate.name}`} className="flex min-h-10 items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-left disabled:opacity-50" disabled={paired} key={`${candidate.id}:${candidate.host}`} onClick={() => addCandidate(candidate)} type="button"><RadioTower className="size-3.5 text-[var(--accent)]" /><span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{candidate.name}</b><small className="block truncate text-[8px] text-[var(--text-muted)]">{candidate.host}</small></span>{paired ? <Check className="size-3.5 text-[var(--success)]" /> : <Plus className="size-3.5" />}</button>;
      })}</div>}
      {discovery.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{discovery.error.message}</p>}
      <div className="grid gap-3">{controllers.map((controller, index) => <fieldset className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4" key={controller.id}>
        <legend className="sr-only">Paired controller {index + 1}</legend>
        <div className="flex items-center gap-3"><Check className="size-4 text-[var(--success)]" /><b className="min-w-0 flex-1 truncate text-[11px]">{controller.name}</b><span className="text-[8px] font-semibold uppercase text-[var(--success)]">Paired</span><button aria-label={`Remove ${controller.name}`} className="grid size-8 place-items-center rounded-lg border border-[var(--separator)] text-[var(--text-muted)] hover:text-[var(--danger)]" onClick={() => setControllers((current) => current.filter((_, item) => item !== index))} type="button"><Trash2 className="size-3.5" /></button></div>
        <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Display name<input aria-label={`Bosch controller ${index + 1} name`} className={field} onChange={(event) => setControllers((current) => current.map((item, itemIndex) => itemIndex === index ? { ...item, name: event.target.value } : item))} value={controller.name} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Controller IP<input aria-label={`Bosch controller ${index + 1} IP`} className={field} readOnly value={controller.host} /></label></div>
      </fieldset>)}</div>
    </section>

    {draft && <fieldset className="grid gap-3 rounded-xl border border-[var(--accent)] bg-[var(--surface-muted)] p-4">
      <legend className="sr-only">Pair a Bosch controller</legend>
      <div><h3 className="m-0 text-xs font-semibold">Pair a controller</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Start pairing, then press Controller II briefly. On the original controller, hold its button until the LEDs flash.</p></div>
      <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Display name<input aria-label="New Bosch controller name" className={field} onChange={(event) => setDraft({ ...draft, name: event.target.value })} value={draft.name} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Stable setup ID<input aria-label="New Bosch controller ID" className={field} onChange={(event) => setDraft({ ...draft, id: event.target.value })} value={draft.id} /></label></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Controller IP address<input aria-label="New Bosch controller IP" autoCapitalize="none" className={field} onChange={(event) => setDraft({ ...draft, host: event.target.value })} placeholder="192.168.1.40" value={draft.host} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">System password<input aria-label="Bosch system password" autoComplete="new-password" className={field} onChange={(event) => setDraft({ ...draft, system_password: event.target.value })} type="password" value={draft.system_password} /></label>
      <div className="flex justify-end gap-2"><button className="min-h-9 rounded-lg border border-[var(--separator)] px-3 text-[10px]" onClick={() => setDraft(null)} type="button">Cancel pairing</button><button className="inline-flex min-h-9 items-center gap-2 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={!ready || pairing.isPending} onClick={pair} type="button">{pairing.isPending ? <LoaderCircle className="size-3.5 animate-spin" /> : <KeyRound className="size-3.5" />}{pairing.isPending ? "Pairing…" : "Pair controller"}</button></div>
    </fieldset>}
    {pairing.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{pairing.error.message}</p>}

    <details className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><summary className="cursor-pointer text-[10px] font-semibold">Connection limits</summary><div className="mt-4 grid grid-cols-3 gap-3 max-sm:grid-cols-1"><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Recovery refresh<input aria-label="Bosch recovery refresh" className={field} min={60} max={3600} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={pollSeconds} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Request timeout<input aria-label="Bosch request timeout" className={field} min={1} max={60} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={timeoutSeconds} /></label><label className="grid gap-1 text-[9px] text-[var(--text-muted)]">Event long poll<input aria-label="Bosch event long poll" className={field} min={5} max={60} onChange={(event) => setLongPollSeconds(event.target.valueAsNumber)} type="number" value={longPollSeconds} /></label></div></details>
    {update.isError && <p role="alert" className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || (enabled && controllers.length === 0)} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save Bosch setup"}</button></div>
  </form>;
}
