import { Pencil, ShieldCheck } from "lucide-react";
import { useEffect, useState, type FormEvent } from "react";
import { deviceControlPolicy } from "../domain";
import { useUpdateDevice } from "../queries/useUpdateDevice";
import { useUpdateDeviceControlPolicy } from "../queries/useUpdateDeviceControlPolicy";
import type { Device, DeviceControlPolicy } from "../types";

const policyDescriptions: Record<DeviceControlPolicy, string> = {
  controllable: "Manual controls, scenes, and automations may operate this device.",
  monitor_only: "Keep telemetry, but reject every command from Haven.",
  protected: "Block scenes and automations; require an owner-confirmed manual command.",
};

export default function DeviceSettingsPanel({ device }: { device: Device }) {
  const updateDevice = useUpdateDevice();
  const updatePolicy = useUpdateDeviceControlPolicy();
  const currentPolicy = deviceControlPolicy(device);
  const [name, setName] = useState(device.name);
  const [policy, setPolicy] = useState<DeviceControlPolicy>(currentPolicy);
  const hasControls = device.capabilities.some((capability) => capability.writable);
  const nameChanged = name.trim() !== device.name;
  const policyChanged = hasControls && policy !== currentPolicy;
  const saving = updateDevice.isPending || updatePolicy.isPending;

  useEffect(() => {
    setName(device.name);
    setPolicy(currentPolicy);
  }, [currentPolicy, device.id, device.name]);

  const save = async (event: FormEvent) => {
    event.preventDefault();
    try {
      if (nameChanged) {
        await updateDevice.mutateAsync({
          id: device.id,
          input: { name: name.trim(), room_id: device.room_id },
        });
      }
      if (policyChanged) {
        await updatePolicy.mutateAsync({ id: device.id, controlPolicy: policy });
      }
    } catch {
      // Mutation state renders the actionable error without dismissing the form.
    }
  };

  return (
    <section className="mt-5 rounded-lg border border-[var(--separator)]">
      <div className="border-b border-[var(--separator)] px-4 py-3">
        <h3 className="m-0 flex items-center gap-2 text-xs font-semibold"><Pencil className="size-3.5 text-[var(--accent)]" />Device settings</h3>
        <p className="m-0 mt-0.5 text-[9px] text-[var(--text-muted)]">Give this device a useful name and decide how Haven may control it.</p>
      </div>
      <form className="grid gap-4 p-4" onSubmit={(event) => void save(event)}>
        <label className="grid gap-1.5 text-[10px] font-medium">
          Name
          <input aria-label="Device name" className="h-10 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs outline-none focus:border-[var(--accent)]" maxLength={80} onChange={(event) => setName(event.target.value)} value={name} />
        </label>
        {hasControls && (
          <label className="grid gap-1.5 text-[10px] font-medium">
            Control policy
            <select aria-label="Control policy" className="h-10 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs outline-none focus:border-[var(--accent)]" onChange={(event) => setPolicy(event.target.value as DeviceControlPolicy)} value={policy}>
              <option value="controllable">Controllable</option>
              <option value="monitor_only">Monitor only</option>
              <option value="protected">Protected</option>
            </select>
            <span className="flex items-start gap-2 text-[9px] font-normal leading-relaxed text-[var(--text-muted)]"><ShieldCheck className="mt-0.5 size-3 shrink-0" />{policyDescriptions[policy]}</span>
          </label>
        )}
        {(updateDevice.isError || updatePolicy.isError) && <p className="m-0 text-[10px] text-red-500">Haven could not save these device settings.</p>}
        <div className="flex justify-end">
          <button className="min-h-9 rounded-md bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:opacity-45" disabled={saving || !name.trim() || (!nameChanged && !policyChanged)} type="submit">{saving ? "Saving…" : "Save changes"}</button>
        </div>
      </form>
    </section>
  );
}
