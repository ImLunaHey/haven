import { Bluetooth, Check, HousePlug, LoaderCircle, Radio, ScanSearch } from "lucide-react";
import { useState } from "react";
import { useDiscoverHomeKit } from "../queries/useDiscoverHomeKit";
import { useHomeKitControllerQuery } from "../queries/useHomeKitControllerQuery";
import { usePairHomeKit } from "../queries/usePairHomeKit";

export default function HomeKitCommissioningPanel() {
  const status = useHomeKitControllerQuery();
  const discover = useDiscoverHomeKit();
  const pair = usePairHomeKit();
  const [selected, setSelected] = useState<string | null>(null);
  const [code, setCode] = useState("");
  const data = status.data;
  const scan = () => discover.mutate(undefined);
  const submit = () => {
    if (!selected) return;
    pair.mutate({ accessory_id: selected, setup_code: code }, { onSuccess: () => { setSelected(null); setCode(""); } });
  };
  return <section className="mt-4 overflow-hidden rounded-xl border border-[var(--separator)]" aria-labelledby="homekit-controller-title">
    <div className="flex items-start gap-3 p-4"><span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><HousePlug className="size-4" /></span><div className="min-w-0 flex-1"><h3 id="homekit-controller-title" className="m-0 text-xs font-semibold">HomeKit pairing</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{data?.detail ?? "Opening the local controller…"}</p></div><button className="inline-flex min-h-9 shrink-0 items-center gap-1.5 rounded-lg bg-[var(--accent)] px-3 text-[9px] font-semibold text-white disabled:opacity-50" disabled={discover.isPending || status.isPending} onClick={scan} type="button">{discover.isPending ? <LoaderCircle className="size-3 animate-spin" /> : <ScanSearch className="size-3" />}{discover.isPending ? "Scanning…" : "Scan"}</button></div>
    {data && data.paired_accessories.length > 0 && <div className="flex items-center gap-2 border-t border-[var(--separator)] px-4 py-2.5 text-[9px] text-[var(--success)]"><Check className="size-3" />{data.paired_accessories.length} securely paired</div>}
    {(data?.discovered ?? []).filter((accessory) => !accessory.paired).map((accessory) => <div className="border-t border-[var(--separator)] p-4" key={accessory.id}><div className="flex items-center gap-3"><span className="grid size-8 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--text-muted)]">{accessory.transport === "bluetooth" ? <Bluetooth className="size-3.5" /> : <Radio className="size-3.5" />}</span><span className="min-w-0 flex-1"><b className="block truncate text-[10px]">{accessory.name}</b><small className="text-[8px] uppercase tracking-wide text-[var(--text-muted)]">{accessory.transport} · category {accessory.category}</small></span><button className="min-h-8 rounded-lg border border-[var(--separator)] px-3 text-[9px] font-semibold" onClick={() => setSelected(accessory.id)} type="button">Pair</button></div>{selected === accessory.id && <div className="mt-3 flex gap-2 max-sm:flex-col"><label className="sr-only" htmlFor={`homekit-code-${accessory.id}`}>HomeKit setup code</label><input id={`homekit-code-${accessory.id}`} className="min-h-10 min-w-0 flex-1 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs tracking-[0.18em] text-[var(--text)] outline-none focus:border-[var(--accent)]" value={code} onChange={(event) => setCode(event.target.value)} placeholder="123-45-678" inputMode="numeric" autoComplete="one-time-code" /><button className="min-h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-50" disabled={pair.isPending || code.replaceAll("-", "").length !== 8} onClick={submit} type="button">{pair.isPending ? "Pairing…" : "Pair securely"}</button></div>}</div>)}
    {(status.isError || discover.isError || pair.isError) && <p role="alert" className="m-0 border-t border-[var(--separator)] bg-[var(--danger-soft)] px-4 py-3 text-[10px] text-[var(--danger)]">{pair.error?.message ?? discover.error?.message ?? status.error?.message}</p>}
  </section>;
}
