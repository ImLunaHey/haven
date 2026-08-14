import { ArrowUpRight, LoaderCircle, Plus, Router, ShieldCheck, WifiOff } from "lucide-react";
import { useManager } from "@lucid-softworks/dialog-manager";
import { Link } from "react-router-dom";
import { useAuthStatusQuery } from "../queries/useAuthStatusQuery";
import { useUpnpGatewaysQuery } from "../queries/useUpnpGatewaysQuery";
import type { UpnpGateway } from "../types";
import UpnpPortMappingDialog from "./UpnpPortMappingDialog";
import UpnpPortMappingTable from "./UpnpPortMappingTable";
import { openHavenDialog } from "../dialogs";

export default function UpnpGatewayPanel() {
  const dialogs = useManager();
  const overview = useUpnpGatewaysQuery();
  const auth = useAuthStatusQuery();
  const canManage = !auth.data?.enabled || auth.data.user?.role === "owner";
  const openPort = (gateway: UpnpGateway) => {
    openHavenDialog(dialogs, {
      id: `upnp-port-${gateway.id}`,
      ariaLabel: `Open a port on ${gateway.name}`,
      render: (close) => <UpnpPortMappingDialog gateway={gateway} onClose={close} />,
    });
  };

  if (overview.isPending) return <section aria-label="Loading local gateways" className="mt-6 grid min-h-32 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface)]"><LoaderCircle className="size-5 animate-spin text-[var(--text-muted)]" /></section>;
  if (overview.isError) return <section className="mt-6 flex items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4"><WifiOff className="size-5 text-[var(--warning)]" /><div><h2 className="m-0 text-sm font-semibold">Gateway controls unavailable</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Haven will reconnect automatically.</p></div></section>;
  if (overview.data.status === "disabled") return <section className="mt-6 flex min-w-0 items-center gap-4 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--text-muted)]"><Router className="size-5" /></span><div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold">Local gateway automation</h2><p className="m-0 mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">Enable UPnP / IGD to observe WAN health and manage explicit local port mappings.</p></div><Link className="inline-flex min-h-9 shrink-0 items-center gap-1 rounded-md border border-[var(--separator)] px-3 text-[10px] font-semibold text-[var(--text)]" to="/settings">Set up <ArrowUpRight className="size-3" /></Link></section>;

  return (
    <section className="mt-6 min-w-0 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm" aria-labelledby="gateway-title">
      <header className="flex items-center gap-3 p-4"><span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><Router className="size-5" /></span><div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold" id="gateway-title">Internet gateways</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Firewall exposure observed directly over your local network</p></div><span className="inline-flex shrink-0 items-center gap-1.5 text-[10px] text-[var(--text-muted)]"><i className="size-1.5 rounded-full bg-emerald-500" /> Live</span></header>
      {!overview.data.gateways.length && <div className="grid min-h-28 place-items-center border-t border-[var(--separator)] p-5 text-center"><div><Router className="mx-auto size-5 text-[var(--text-muted)]" /><p className="m-0 mt-2 text-xs font-medium">Looking for an internet gateway</p><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Discovery and reconnects happen automatically.</p></div></div>}
      <div className="grid gap-4 border-t border-[var(--separator)] p-4">{overview.data.gateways.map((gateway) => <article className="min-w-0 overflow-hidden rounded-lg border border-[var(--separator)]" key={gateway.id}><div className="flex min-w-0 items-center gap-3 p-3"><ShieldCheck className="size-4 shrink-0 text-emerald-500" /><div className="min-w-0 flex-1"><h3 className="m-0 truncate text-xs font-semibold">{gateway.name}</h3><p className="m-0 mt-0.5 truncate text-[9px] text-[var(--text-muted)]">{gateway.external_address ?? "External address unavailable"} · {gateway.mappings.length} mapping{gateway.mappings.length === 1 ? "" : "s"}</p></div>{canManage && <button className="inline-flex min-h-8 shrink-0 items-center gap-1.5 rounded-md bg-[var(--accent)] px-3 text-[10px] font-semibold text-white" onClick={() => openPort(gateway)} type="button"><Plus className="size-3.5" />Open port</button>}</div>{gateway.error ? <p className="m-0 border-t border-[var(--separator)] p-3 text-[10px] text-[var(--warning)]">{gateway.error}</p> : <UpnpPortMappingTable canManage={canManage} gatewayId={gateway.id} mappings={gateway.mappings} />}{gateway.mappings_truncated && <p className="m-0 border-t border-[var(--separator)] p-3 text-[9px] text-[var(--warning)]">Showing the first 256 mappings.</p>}</article>)}</div>
      {!canManage && overview.data.gateways.length > 0 && <p className="m-0 border-t border-[var(--separator)] p-3 text-[9px] text-[var(--text-muted)]">Only the household owner can change gateway firewall mappings.</p>}
    </section>
  );
}
