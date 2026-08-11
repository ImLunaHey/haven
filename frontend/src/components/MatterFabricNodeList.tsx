import type { MatterNodeSummary } from "../types";

export default function MatterFabricNodeList({ nodes }: { nodes: MatterNodeSummary[] }) {
  if (nodes.length === 0) return null;
  return (
    <section className="mt-3 border-t border-[var(--separator)] pt-3" aria-labelledby="matter-fabric-title">
      <p className="m-0 text-[9px] font-semibold uppercase tracking-wide text-[var(--text-muted)]" id="matter-fabric-title">On this fabric</p>
      <div className="mt-2 grid gap-1.5">
        {nodes.map((node) => (
          <div className="flex items-center justify-between gap-3 rounded-lg bg-[var(--surface)] px-3 py-2" key={node.node_id}>
            <span className="truncate text-[10px] font-medium">{node.label ?? "Matter device"}</span>
            <span className="font-mono text-[8px] text-[var(--text-muted)]">{node.node_id.slice(-8)}</span>
          </div>
        ))}
      </div>
    </section>
  );
}
