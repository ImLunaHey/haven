import { Check, CircleDashed, LoaderCircle, PackageCheck, Sparkles } from "lucide-react";
import { useAutomationPacksQuery } from "../queries/useAutomationPacksQuery";
import { useInstallAutomationPack } from "../queries/useInstallAutomationPack";

export default function AutomationPacks() {
  const packs = useAutomationPacksQuery();
  const install = useInstallAutomationPack();
  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] overflow-hidden p-0!" aria-labelledby="automation-packs-title">
      <div className="flex items-start gap-3 border-b border-[var(--separator)] p-4">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Sparkles className="size-4" /></span>
        <div><h2 id="automation-packs-title" className="m-0 text-xs font-semibold">Automatic household packs</h2><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Haven builds these only from capabilities that really exist in your rooms. Missing hardware is explained instead of simulated.</p></div>
      </div>
      <div className="grid grid-cols-2 gap-px bg-[var(--separator)] max-md:grid-cols-1">
        {(packs.data ?? []).map((pack) => {
          const installed = pack.state === "installed";
          const ready = pack.state === "ready";
          return <article className="flex min-w-0 gap-3 bg-[var(--surface)] p-4" key={pack.id}><span className={`grid size-8 shrink-0 place-items-center rounded-lg ${installed ? "bg-[var(--success-soft)] text-[var(--success)]" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>{installed ? <Check className="size-3.5" /> : ready ? <PackageCheck className="size-3.5" /> : <CircleDashed className="size-3.5" />}</span><div className="min-w-0 flex-1"><b className="block text-[11px]">{pack.name}</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{pack.description}</p>{pack.missing_requirements.length > 0 && <small className="mt-2 block text-[8px] text-[var(--warning)]">Needs {pack.missing_requirements.join(" · ")}</small>}<div className="mt-3 flex items-center justify-between gap-3"><small className="text-[8px] text-[var(--text-muted)]">{pack.automation_count ? `${pack.automation_count} coordinated ${pack.automation_count === 1 ? "rule" : "rules"}` : "Waiting for hardware"}</small><button aria-label={`Install ${pack.name}`} className={`inline-flex min-h-8 items-center gap-1.5 rounded-lg px-3 text-[9px] font-semibold ${installed ? "bg-[var(--surface-muted)] text-[var(--success)]" : ready ? "bg-[var(--accent)] text-white" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`} disabled={!ready || install.isPending} onClick={() => install.mutate(pack.id)} type="button">{install.isPending && install.variables === pack.id ? <LoaderCircle className="size-3 animate-spin" /> : installed ? <Check className="size-3" /> : <Sparkles className="size-3" />}{installed ? "Installed" : ready ? "Install" : "Unavailable"}</button></div></div></article>;
        })}
      </div>
      {packs.isPending && <p className="m-0 px-4 py-6 text-center text-[10px] text-[var(--text-muted)]">Matching your rooms and capabilities…</p>}
      {packs.isError && <p role="alert" className="m-0 px-4 py-4 text-[10px] text-[var(--danger)]">Automation packs are temporarily unavailable.</p>}
      {install.isError && <p role="alert" className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[10px] text-[var(--danger)]">{install.error.message}</p>}
    </section>
  );
}
