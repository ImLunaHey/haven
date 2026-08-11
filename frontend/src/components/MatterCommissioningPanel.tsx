import { Cpu, Radio, ShieldCheck } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useCommissionMatterDevice } from "../queries/useCommissionMatterDevice";
import { useMatterCommissioningQuery } from "../queries/useMatterCommissioningQuery";
import type { MatterCommissionTransport } from "../types";

export default function MatterCommissioningPanel() {
  const status = useMatterCommissioningQuery();
  const commission = useCommissionMatterDevice();
  const [setupCode, setSetupCode] = useState("");
  const [label, setLabel] = useState("");
  const [transport, setTransport] = useState<MatterCommissionTransport>("ip");

  const submit = (event: FormEvent) => {
    event.preventDefault();
    commission.mutate({ setup_code: setupCode.trim(), label: label.trim(), transport });
  };
  if (status.isPending) {
    return <p className="m-0 py-4 text-[10px] text-[var(--text-muted)]">Checking Matter fabric…</p>;
  }
  if (status.isError) {
    return <p className="m-0 py-4 text-[10px] text-[var(--text-muted)]">Matter status is temporarily unavailable.</p>;
  }

  const data = status.data;
  const ready = data.state === "ready";
  return (
    <div className="mt-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-3.5">
      <div className="flex items-start gap-3">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface)] shadow-sm">
          <Cpu className="size-4 text-[var(--accent)]" />
        </span>
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <b className="text-xs">Add a Matter device</b>
            <span className="rounded-full bg-[var(--surface)] px-2 py-1 text-[8px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">
              {data.state}
            </span>
          </div>
          <p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{data.detail}</p>
        </div>
      </div>

      {ready && (
        <form className="mt-3 grid gap-2.5" onSubmit={submit}>
          <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">
            Device name
            <input
              className="h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]"
              maxLength={80}
              onChange={(event) => setLabel(event.target.value)}
              placeholder="Hallway sensor"
              required
              value={label}
            />
          </label>
          <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">
            QR or manual pairing code
            <input
              autoCapitalize="characters"
              className="h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]"
              onChange={(event) => setSetupCode(event.target.value)}
              placeholder="MT:… or 1234-567-8901"
              required
              value={setupCode}
            />
          </label>
          <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">
            Pairing path
            <select
              className="h-10 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]"
              onChange={(event) => setTransport(event.target.value as MatterCommissionTransport)}
              value={transport}
            >
              <option value="ip">Already on this network / multi-admin</option>
              {data.thread_credentials_configured && <option value="ble_thread">New Thread device over Bluetooth</option>}
              {data.wifi_credentials_configured && <option value="ble_wifi">New Wi-Fi device over Bluetooth</option>}
            </select>
          </label>
          <div className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]">
            {transport === "ip" ? <Radio className="size-3.5" /> : <ShieldCheck className="size-3.5" />}
            {transport === "ip"
              ? "Apple Home stays connected. Haven joins as a second controller."
              : "Haven will provision the configured local network after attestation succeeds."}
          </div>
          {transport === "ip" && (
            <ol className="m-0 grid list-none gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3 text-[9px] leading-relaxed text-[var(--text-muted)]">
              <li className="flex gap-2"><b className="grid size-4 shrink-0 place-items-center rounded-full bg-[var(--accent-soft)] text-[8px] text-[var(--accent)]">1</b><span>Open the accessory settings in Apple Home and choose <strong className="text-[var(--text)]">Turn On Pairing Mode</strong>.</span></li>
              <li className="flex gap-2"><b className="grid size-4 shrink-0 place-items-center rounded-full bg-[var(--accent-soft)] text-[8px] text-[var(--accent)]">2</b><span>Copy the new pairing code Apple shows. The original sticker code will not reopen an existing fabric.</span></li>
              <li className="flex gap-2"><b className="grid size-4 shrink-0 place-items-center rounded-full bg-[var(--accent-soft)] text-[8px] text-[var(--accent)]">3</b><span>Paste that code above and add the device while its temporary pairing window is open.</span></li>
            </ol>
          )}
          {commission.isError && (
            <p role="alert" className="m-0 text-[9px] text-[var(--danger)]">
              Pairing did not complete. Check the code, device pairing mode, and local network.
            </p>
          )}
          <button
            className="h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white transition-opacity disabled:cursor-not-allowed disabled:opacity-50"
            disabled={commission.isPending || !setupCode.trim() || !label.trim()}
            type="submit"
          >
            {commission.isPending ? "Pairing securely…" : "Add device"}
          </button>
        </form>
      )}

      {data.commissioned_nodes.length > 0 && (
        <div className="mt-3 border-t border-[var(--separator)] pt-3">
          <p className="m-0 text-[9px] font-semibold uppercase tracking-wide text-[var(--text-muted)]">On this fabric</p>
          <div className="mt-2 grid gap-1.5">
            {data.commissioned_nodes.map((node) => (
              <div className="flex items-center justify-between gap-3 rounded-lg bg-[var(--surface)] px-3 py-2" key={node.node_id}>
                <span className="truncate text-[10px] font-medium">{node.label ?? "Matter device"}</span>
                <span className="font-mono text-[8px] text-[var(--text-muted)]">{node.node_id.slice(-8)}</span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
