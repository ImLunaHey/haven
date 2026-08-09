import {
  createColumnHelper,
  createPaginatedRowModel,
  createSortedRowModel,
  flexRender,
  rowPaginationFeature,
  rowSortingFeature,
  tableFeatures,
  useTable,
} from "@tanstack/react-table";
import { ArrowDown, ArrowUp, ChevronsUpDown, ExternalLink } from "lucide-react";
import type { IntegrationCompatibility } from "../data/types";
import { IntegrationCard } from "./IntegrationCard";
import { SupportBadge } from "./SupportBadge";

interface IntegrationTableProps {
  integrations: IntegrationCompatibility[];
}

const features = tableFeatures({
  rowPaginationFeature,
  rowSortingFeature,
  paginatedRowModel: createPaginatedRowModel(),
  sortedRowModel: createSortedRowModel(),
});

const columnHelper = createColumnHelper<typeof features, IntegrationCompatibility>();
const columns = columnHelper.columns([
  columnHelper.accessor("name", {
    header: "Integration",
    cell: ({ row, getValue }) => (
      <div className="min-w-44">
        <p className="font-semibold text-strong">{getValue()}</p>
        <p className="mt-0.5 font-mono text-[11px] text-subtle">{row.original.domain}</p>
      </div>
    ),
  }),
  columnHelper.accessor("level", {
    header: "Haven status",
    cell: ({ getValue }) => <SupportBadge level={getValue()} />,
  }),
  columnHelper.accessor("supportSummary", {
    header: "What works",
    enableSorting: false,
    cell: ({ row, getValue }) => (
      <div className="max-w-2xl">
        <p className="text-sm leading-6 text-muted">{getValue()}</p>
        {row.original.evidence ? (
          <p className="mt-1.5 font-mono text-[10px] text-subtle">{row.original.evidence}</p>
        ) : null}
      </div>
    ),
  }),
  columnHelper.display({
    id: "reference",
    header: "Reference",
    cell: ({ row }) => (
      <a
        aria-label={`Open Home Assistant documentation for ${row.original.name}`}
        className="inline-grid size-9 place-items-center rounded-lg text-muted transition hover:bg-hover hover:text-strong focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
        href={`https://www.home-assistant.io/integrations/${row.original.domain}`}
        rel="noreferrer"
        target="_blank"
      >
        <ExternalLink aria-hidden="true" size={15} />
      </a>
    ),
  }),
]);

export const IntegrationTable = ({ integrations }: IntegrationTableProps) => {
  const table = useTable({
    data: integrations,
    columns,
    features,
    initialState: { pagination: { pageIndex: 0, pageSize: 50 } },
  });

  const pageRows = table.getRowModel().rows;
  const pageCount = Math.max(table.getPageCount(), 1);

  return (
    <section aria-label="Integration compatibility results" className="mt-4">
      <div className="grid gap-3 md:hidden">
        {pageRows.map((row) => (
          <IntegrationCard integration={row.original} key={row.id} />
        ))}
      </div>
      <div className="hidden overflow-hidden rounded-2xl border border-line bg-surface md:block">
        <table className="w-full border-collapse text-left">
          <thead className="bg-surface-raised">
            {table.getHeaderGroups().map((headerGroup) => (
              <tr key={headerGroup.id}>
                {headerGroup.headers.map((header) => (
                  <th className="border-b border-line px-4 py-3 text-[11px] font-semibold uppercase tracking-[0.09em] text-subtle" key={header.id}>
                    {header.isPlaceholder ? null : header.column.getCanSort() ? (
                      <button
                        className="inline-flex min-h-8 items-center gap-1.5 rounded-lg focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
                        onClick={header.column.getToggleSortingHandler()}
                        type="button"
                      >
                        {flexRender(header.column.columnDef.header, header.getContext())}
                        {header.column.getIsSorted() === "asc" ? (
                          <ArrowUp aria-hidden="true" size={13} />
                        ) : header.column.getIsSorted() === "desc" ? (
                          <ArrowDown aria-hidden="true" size={13} />
                        ) : (
                          <ChevronsUpDown aria-hidden="true" size={13} />
                        )}
                      </button>
                    ) : (
                      flexRender(header.column.columnDef.header, header.getContext())
                    )}
                  </th>
                ))}
              </tr>
            ))}
          </thead>
          <tbody>
            {pageRows.map((row) => (
              <tr className="align-top transition hover:bg-hover" key={row.id}>
                {row.getAllCells().map((cell) => (
                  <td className="border-b border-line px-4 py-4 last:text-right" key={cell.id}>
                    {flexRender(cell.column.columnDef.cell, cell.getContext())}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {pageRows.length === 0 ? (
        <div className="rounded-2xl border border-dashed border-line p-10 text-center text-sm text-muted">
          No integrations match those filters.
        </div>
      ) : null}
      <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
        <p className="text-xs tabular-nums text-subtle">
          Page {table.state.pagination.pageIndex + 1} of {pageCount}
        </p>
        <div className="flex gap-2">
          <button
            className="min-h-10 rounded-xl border border-line bg-surface px-4 text-xs font-semibold text-muted transition hover:border-line-strong hover:text-strong disabled:cursor-not-allowed disabled:opacity-40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
            disabled={!table.getCanPreviousPage()}
            onClick={() => table.previousPage()}
            type="button"
          >
            Previous
          </button>
          <button
            className="min-h-10 rounded-xl border border-line bg-surface px-4 text-xs font-semibold text-muted transition hover:border-line-strong hover:text-strong disabled:cursor-not-allowed disabled:opacity-40 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent"
            disabled={!table.getCanNextPage()}
            onClick={() => table.nextPage()}
            type="button"
          >
            Next
          </button>
        </div>
      </div>
    </section>
  );
};
