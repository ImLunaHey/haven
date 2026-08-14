import { createColumnHelper, useTable } from "@tanstack/react-table";
import { ArrowDownUp, Check, LoaderCircle, Trash2, X } from "lucide-react";
import { useMemo, useState } from "react";
import { useDeleteUpnpPortMapping } from "../queries/useDeleteUpnpPortMapping";
import type { UpnpPortMapping } from "../types";
import { networkClientTableFeatures } from "./networkClientTableFeatures";

const columnHelper = createColumnHelper<typeof networkClientTableFeatures, UpnpPortMapping>();

export default function UpnpPortMappingTable({
  gatewayId,
  mappings,
  canManage,
}: {
  gatewayId: string;
  mappings: UpnpPortMapping[];
  canManage: boolean;
}) {
  const remove = useDeleteUpnpPortMapping();
  const [confirmKey, setConfirmKey] = useState<string | null>(null);
  const columns = useMemo(() => columnHelper.columns([
    columnHelper.accessor("description", {
      header: "Service",
      cell: ({ row }) => <div className="min-w-0"><strong className="block truncate text-xs">{row.original.description || "Unnamed service"}</strong><small className="font-mono text-[9px] uppercase text-[var(--text-muted)]">{row.original.protocol}</small></div>,
    }),
    columnHelper.accessor("external_port", {
      header: "Public port",
      cell: ({ row }) => <span className="font-mono text-xs">{row.original.external_port}</span>,
    }),
    columnHelper.accessor((mapping) => `${mapping.internal_client}:${mapping.internal_port}`, {
      id: "destination",
      header: "Local destination",
      cell: ({ row }) => <span className="block truncate font-mono text-[10px]">{row.original.internal_client}:{row.original.internal_port}</span>,
    }),
    columnHelper.accessor("lease_seconds", {
      header: "Lease",
      cell: ({ row }) => <span className="text-[10px] text-[var(--text-muted)]">{row.original.lease_seconds === 0 ? "Permanent" : `${Math.ceil(row.original.lease_seconds / 3600)}h`}</span>,
    }),
    columnHelper.display({
      id: "actions",
      header: "",
      cell: ({ row }) => {
        const mapping = row.original;
        const key = `${mapping.protocol}:${mapping.external_port}:${mapping.remote_host ?? ""}`;
        if (!canManage) return null;
        if (confirmKey === key) return <span className="flex justify-end gap-1"><button aria-label={`Confirm closing ${mapping.protocol.toUpperCase()} port ${mapping.external_port}`} className="grid size-7 place-items-center rounded-md bg-[var(--danger)] text-white" disabled={remove.isPending} onClick={() => remove.mutate({ gatewayId, input: { remote_host: mapping.remote_host, external_port: mapping.external_port, protocol: mapping.protocol } }, { onSuccess: () => setConfirmKey(null) })} type="button">{remove.isPending ? <LoaderCircle className="size-3.5 animate-spin" /> : <Check className="size-3.5" />}</button><button aria-label="Cancel removing mapping" className="grid size-7 place-items-center rounded-md border border-[var(--separator)] text-[var(--text-muted)]" disabled={remove.isPending} onClick={() => setConfirmKey(null)} type="button"><X className="size-3.5" /></button></span>;
        return <button aria-label={`Close ${mapping.protocol.toUpperCase()} port ${mapping.external_port}`} className="ml-auto grid size-7 place-items-center rounded-md text-[var(--text-muted)] transition hover:bg-[color-mix(in_srgb,var(--danger)_10%,transparent)] hover:text-[var(--danger)]" onClick={() => setConfirmKey(key)} type="button"><Trash2 className="size-3.5" /></button>;
      },
    }),
  ]), [canManage, confirmKey, gatewayId, remove]);
  const table = useTable({ features: networkClientTableFeatures, data: mappings, columns, initialState: { sorting: [{ id: "external_port", desc: false }] } });

  if (!mappings.length) return <p className="m-0 p-6 text-center text-[11px] text-[var(--text-muted)]">No external ports are open through this gateway.</p>;

  return (
    <>
      <table aria-label="Gateway port mappings" className="w-full table-fixed border-collapse max-md:hidden">
        <thead className="border-y border-[var(--separator)] bg-[var(--surface-muted)]/60">{table.getHeaderGroups().map((group) => <tr key={group.id}>{group.headers.map((header) => <th className={`${header.id === "description" ? "w-[28%]" : ""} ${header.id === "destination" ? "w-[32%]" : ""} ${header.id === "actions" ? "w-14" : ""} px-4 py-2 text-left text-[9px] font-semibold uppercase tracking-wider text-[var(--text-muted)]`} key={header.id}>{header.id === "actions" ? null : <button aria-label={`Sort by ${header.id.replaceAll("_", " ")}`} className="inline-flex items-center gap-1 hover:text-[var(--text)]" onClick={header.column.getToggleSortingHandler()} type="button"><table.FlexRender header={header} /><ArrowDownUp className="size-2.5" /></button>}</th>)}</tr>)}</thead>
        <tbody>{table.getRowModel().rows.map((row) => <tr className="border-b border-[var(--separator)] last:border-b-0" key={row.id}>{row.getAllCells().map((cell) => <td className="min-w-0 px-4 py-3" key={cell.id}><table.FlexRender cell={cell} /></td>)}</tr>)}</tbody>
      </table>
      <div className="grid gap-2 p-3 md:hidden">{mappings.map((mapping) => { const key = `${mapping.protocol}:${mapping.external_port}:${mapping.remote_host ?? ""}`; return <article className="min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-3" key={key}><div className="flex min-w-0 items-start gap-3"><div className="min-w-0 flex-1"><strong className="block truncate text-xs">{mapping.description || "Unnamed service"}</strong><p className="m-0 mt-1 truncate font-mono text-[10px] text-[var(--text-muted)]">{mapping.protocol.toUpperCase()} {mapping.external_port} → {mapping.internal_client}:{mapping.internal_port}</p></div>{canManage && (confirmKey === key ? <span className="flex shrink-0 gap-1"><button aria-label={`Confirm closing ${mapping.protocol.toUpperCase()} port ${mapping.external_port}`} className="grid size-8 place-items-center rounded-md bg-[var(--danger)] text-white" disabled={remove.isPending} onClick={() => remove.mutate({ gatewayId, input: { remote_host: mapping.remote_host, external_port: mapping.external_port, protocol: mapping.protocol } }, { onSuccess: () => setConfirmKey(null) })} type="button">{remove.isPending ? <LoaderCircle className="size-3.5 animate-spin" /> : <Check className="size-3.5" />}</button><button aria-label="Cancel removing mapping" className="grid size-8 place-items-center rounded-md border border-[var(--separator)]" onClick={() => setConfirmKey(null)} type="button"><X className="size-3.5" /></button></span> : <button aria-label={`Close ${mapping.protocol.toUpperCase()} port ${mapping.external_port}`} className="grid size-8 shrink-0 place-items-center rounded-md text-[var(--text-muted)]" onClick={() => setConfirmKey(key)} type="button"><Trash2 className="size-3.5" /></button>)}</div></article>; })}</div>
      {remove.isError && <p className="m-0 border-t border-[var(--separator)] p-3 text-[10px] text-[var(--danger)]" role="alert">{remove.error.message}</p>}
    </>
  );
}
