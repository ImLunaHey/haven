import {
  createColumnHelper,
  useTable,
} from "@tanstack/react-table";
import { ArrowDownUp, Cable, Wifi } from "lucide-react";
import { formatDataRate, formatUptime } from "../network";
import type { NetworkClient } from "../types";
import NetworkClientRow from "./NetworkClientRow";
import { networkClientTableFeatures } from "./networkClientTableFeatures";

const columnHelper = createColumnHelper<typeof networkClientTableFeatures, NetworkClient>();
const columns = columnHelper.columns([
  columnHelper.accessor("name", {
    header: "Client",
    cell: ({ row }) => {
      const client = row.original;
      const wired = client.connection === "wired";
      return (
        <div className="flex min-w-0 items-center gap-3">
          <span className="grid size-8 shrink-0 place-items-center rounded-md bg-[var(--surface-muted)] text-[var(--text-muted)]">
            {wired ? <Cable className="size-4" /> : <Wifi className="size-4" />}
          </span>
          <div className="min-w-0">
            <h3 className="truncate text-sm font-medium text-[var(--text)]">{client.name}</h3>
            <p className="truncate text-[11px] text-[var(--text-muted)]">
              {client.vendor ?? "Unknown vendor"} · {client.ip_address ?? "No address"}
            </p>
          </div>
        </div>
      );
    },
  }),
  columnHelper.accessor((client) => client.connected_to ?? "", {
    id: "connected",
    header: "Connected via",
    cell: ({ row }) => (
      <div className="min-w-0">
        <p className="truncate text-xs font-medium text-[var(--text)]">{row.original.connected_to ?? "Direct connection"}</p>
        <p className="truncate text-[11px] text-[var(--text-muted)]">{row.original.network ?? "Default network"}</p>
      </div>
    ),
  }),
  columnHelper.accessor((client) => client.download_bps + client.upload_bps, {
    id: "traffic",
    header: "Traffic",
    cell: ({ row }) => (
      <div>
        <p className="text-xs font-medium text-[var(--text)]">↓ {formatDataRate(row.original.download_bps)}</p>
        <p className="text-[11px] text-[var(--text-muted)]">↑ {formatDataRate(row.original.upload_bps)}</p>
      </div>
    ),
  }),
  columnHelper.accessor("connection", {
    header: "Connection",
    cell: ({ row }) => (
      <div className="text-right">
        <p className="text-xs font-medium capitalize text-[var(--text)]">{row.original.connection}</p>
        <p className="text-[11px] text-[var(--text-muted)]">
          {row.original.signal_dbm == null ? formatUptime(row.original.uptime_seconds) : `${row.original.signal_dbm} dBm`}
        </p>
      </div>
    ),
  }),
]);

export default function NetworkClientTable({
  clients,
  onSelect,
  emptyMessage = "No clients match this view.",
}: {
  clients: NetworkClient[];
  onSelect: (client: NetworkClient) => void;
  emptyMessage?: string;
}) {
  const table = useTable({
    features: networkClientTableFeatures,
    data: clients,
    columns,
    initialState: { sorting: [{ id: "name", desc: false }] },
  });

  if (!clients.length) {
    return <p className="m-0 p-8 text-center text-sm text-[var(--text-muted)]">{emptyMessage}</p>;
  }

  return (
    <table className="w-full table-fixed border-collapse" aria-label="Connected network clients">
      <thead className="border-b border-[var(--separator)] bg-[var(--surface-muted)]/60">
        {table.getHeaderGroups().map((headerGroup) => (
          <tr key={headerGroup.id}>
            {headerGroup.headers.map((header) => (
              <th
                key={header.id}
                className={`px-4 py-2 text-left text-[9px] font-semibold uppercase tracking-wider text-[var(--text-muted)] ${header.id === "name" ? "w-[38%] max-md:w-[72%]" : ""} ${header.id === "connected" || header.id === "traffic" ? "max-md:hidden" : ""} ${header.id === "connection" ? "w-[18%] text-right max-md:w-[28%]" : ""}`}
              >
                <button
                  aria-label={`Sort by ${String(header.column.columnDef.header)}`}
                  type="button"
                  className={`inline-flex items-center gap-1 hover:text-[var(--text)] ${header.id === "connection" ? "ml-auto" : ""}`}
                  onClick={header.column.getToggleSortingHandler()}
                >
                  <table.FlexRender header={header} />
                  <ArrowDownUp className="size-2.5" />
                </button>
              </th>
            ))}
          </tr>
        ))}
      </thead>
      <tbody>
        {table.getRowModel().rows.map((row) => (
          <NetworkClientRow key={row.id} row={row} onSelect={onSelect} />
        ))}
      </tbody>
    </table>
  );
}
