import { Radio, ShieldCheck } from "lucide-react";
import { useState, type FormEvent } from "react";
import type {
  MatterCommissionableNode,
  MatterCommissionInput,
  MatterCommissioningStatus,
  MatterCommissionTransport,
} from "../types";
import MatterDiscoveredDeviceList from "./MatterDiscoveredDeviceList";

export default function MatterCommissioningForm({
  candidates,
  commissioningError,
  discoveryError,
  isCommissioning,
  isDiscovering,
  onCommission,
  status,
}: {
  candidates: MatterCommissionableNode[];
  commissioningError?: string;
  discoveryError: boolean;
  isCommissioning: boolean;
  isDiscovering: boolean;
  onCommission: (input: MatterCommissionInput) => void;
  status: MatterCommissioningStatus;
}) {
  const [setupCode, setSetupCode] = useState("");
  const [label, setLabel] = useState("");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [transport, setTransport] = useState<MatterCommissionTransport>("ip");

  const selectCandidate = (candidate: MatterCommissionableNode) => {
    setSelectedId(candidate.id);
    setLabel(candidate.name);
    setTransport("ip");
  };
  const submit = (event: FormEvent) => {
    event.preventDefault();
    onCommission({ setup_code: setupCode.trim(), label: label.trim(), transport });
  };

  return (
    <form className="mt-3 grid min-w-0 gap-2.5" onSubmit={submit}>
      <MatterDiscoveredDeviceList
        candidates={candidates}
        error={discoveryError}
        isSearching={isDiscovering}
        onSelect={selectCandidate}
        selectedId={selectedId}
      />
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">
        Device name
        <input className="h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" maxLength={80} onChange={(event) => setLabel(event.target.value)} placeholder="Hallway sensor" required value={label} />
      </label>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">
        QR or manual pairing code
        <input autoCapitalize="characters" className="h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 font-mono text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" onChange={(event) => setSetupCode(event.target.value)} placeholder="MT:… or 1234-567-8901" required value={setupCode} />
      </label>
      <label className="grid gap-1 text-[9px] font-medium text-[var(--text-muted)]">
        Pairing path
        <select className="h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]" onChange={(event) => setTransport(event.target.value as MatterCommissionTransport)} value={transport}>
          <option value="ip">Already on this network / multi-admin</option>
          {status.thread_credentials_configured && <option value="ble_thread">New Thread device over Bluetooth</option>}
          {status.wifi_credentials_configured && <option value="ble_wifi">New Wi-Fi device over Bluetooth</option>}
        </select>
      </label>
      <div className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]">
        {transport === "ip" ? <Radio className="size-3.5" /> : <ShieldCheck className="size-3.5" />}
        {transport === "ip" ? "Apple Home stays connected. Haven joins as a second controller." : "Haven will provision the configured local network after attestation succeeds."}
      </div>
      {transport === "ip" && (
        <ol className="m-0 grid list-none gap-1.5 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3 text-[9px] leading-relaxed text-[var(--text-muted)]">
          <li className="flex gap-2"><b className="grid size-4 shrink-0 place-items-center rounded-full bg-[var(--accent-soft)] text-[8px] text-[var(--accent)]">1</b><span>Open the accessory settings in Apple Home and choose <strong className="text-[var(--text)]">Turn On Pairing Mode</strong>.</span></li>
          <li className="flex gap-2"><b className="grid size-4 shrink-0 place-items-center rounded-full bg-[var(--accent-soft)] text-[8px] text-[var(--accent)]">2</b><span>Copy the new pairing code Apple shows. The original sticker code will not reopen an existing fabric.</span></li>
          <li className="flex gap-2"><b className="grid size-4 shrink-0 place-items-center rounded-full bg-[var(--accent-soft)] text-[8px] text-[var(--accent)]">3</b><span>Paste that code above and add the device while its temporary pairing window is open.</span></li>
        </ol>
      )}
      {commissioningError && <p role="alert" className="m-0 text-[9px] text-[var(--danger)]">{commissioningError}</p>}
      <button className="h-10 rounded-lg bg-[var(--accent)] px-4 text-[10px] font-semibold text-white transition-opacity disabled:cursor-not-allowed disabled:opacity-50" disabled={isCommissioning || !setupCode.trim() || !label.trim()} type="submit">
        {isCommissioning ? "Pairing securely…" : "Add device"}
      </button>
    </form>
  );
}
