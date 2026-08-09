import { flexRender, type Row } from "@tanstack/react-table";
import type { KeyboardEvent } from "react";
import type { NetworkClient } from "../types";
import type { networkClientTableFeatures } from "./networkClientTableFeatures";

export default function NetworkClientRow({
  row,
  onSelect,
}: {
  row: Row<typeof networkClientTableFeatures, NetworkClient>;
  onSelect: (client: NetworkClient) => void;
}) {
  const selectWithKeyboard = (event: KeyboardEvent<HTMLTableRowElement>) => {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      onSelect(row.original);
    }
  };

  return (
    <tr
      className="cursor-pointer border-b border-[var(--separator)] outline-none transition-colors last:border-b-0 hover:bg-[var(--surface-muted)] focus-visible:bg-[var(--accent-soft)]"
      tabIndex={0}
      aria-label={`Open ${row.original.name} details`}
      onClick={() => onSelect(row.original)}
      onKeyDown={selectWithKeyboard}
    >
      {row.getAllCells().map((cell) => (
        <td
          key={cell.id}
          className={`min-w-0 px-4 py-3 align-middle ${cell.column.id === "connected" || cell.column.id === "traffic" ? "max-md:hidden" : ""} ${cell.column.id === "connection" ? "text-right" : ""}`}
        >
          {flexRender(cell.column.columnDef.cell, cell.getContext())}
        </td>
      ))}
    </tr>
  );
}
