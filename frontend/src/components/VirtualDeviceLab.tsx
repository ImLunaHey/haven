import { FlaskConical, Plus, Trash2 } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useCreateVirtualDevice } from "../queries/useCreateVirtualDevice";
import { useDeleteVirtualDevice } from "../queries/useDeleteVirtualDevice";
import { useVirtualDeviceTemplatesQuery } from "../queries/useVirtualDeviceTemplatesQuery";
import type { Room, VirtualDeviceTemplate } from "../types";
import { defaultHelperDraft, helperOptionsFromDraft, helperTemplates } from "../helperOptions";
import HelperOptionsFields from "./HelperOptionsFields";

export default function VirtualDeviceLab({ rooms }: { rooms: Room[] }) {
  const templates = useVirtualDeviceTemplatesQuery();
  const createDevice = useCreateVirtualDevice();
  const deleteDevice = useDeleteVirtualDevice();
  const [template, setTemplate] = useState<VirtualDeviceTemplate>("light");
  const [roomId, setRoomId] = useState(rooms[0]?.id ?? "");
  const [name, setName] = useState("");
  const [helperDraft, setHelperDraft] = useState(defaultHelperDraft);
  useEffect(() => {
    if (!rooms.some((room) => room.id === roomId)) setRoomId(rooms[0]?.id ?? "");
  }, [roomId, rooms]);
  const devices = useMemo(
    () =>
      rooms.flatMap((room) =>
        room.devices
          .filter((device) => ["virtual", "helper"].includes(device.metadata.integration ?? ""))
          .map((device) => ({ device, room })),
      ),
    [rooms],
  );
  const helperCapabilities = useMemo(
    () => rooms.flatMap((room) => room.devices.flatMap((device) => device.capabilities
      .filter((capability) => ["number", "boolean"].includes(typeof capability.value))
      .map((capability) => ({ id: capability.id, label: `${room.name} · ${device.name} · ${capability.name}`, valueType: typeof capability.value as "number" | "boolean", writable: capability.writable })))),
    [rooms],
  );
  const fieldClass =
    "min-h-10 min-w-0 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]";
  return (
    <section id="virtual-devices" className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px] scroll-mt-5">
      <div className="mb-3 flex items-start gap-3">
        <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]">
          <FlaskConical className="size-4" />
        </span>
        <div className="min-w-0">
          <h2 className="m-0 text-[13px] font-semibold">Virtual device lab</h2>
          <p className="mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">
            Add only the test hardware you need. It persists and uses the real event, history,
            automation, camera, and command paths.
          </p>
        </div>
      </div>
      <form
        className="grid gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          createDevice.mutate(
            { template, room_id: roomId, name: name.trim() || null, helper: helperOptionsFromDraft(template, helperDraft) },
            { onSuccess: () => setName("") },
          );
        }}
      >
        <div className="grid grid-cols-2 gap-2 max-sm:grid-cols-1">
          <label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">
            Device type
            <select
              aria-label="Virtual device type"
              className={fieldClass}
              value={template}
              onChange={(event) => {
                const next = event.target.value as VirtualDeviceTemplate;
                const draft = defaultHelperDraft();
                const firstNumber = helperCapabilities.find((capability) => capability.valueType === "number")?.id;
                const firstSwitch = helperCapabilities.find((capability) => capability.valueType === "boolean" && capability.writable)?.id;
                const firstBoolean = helperCapabilities.find((capability) => capability.valueType === "boolean")?.id;
                if (["threshold", "min_max", "derivative", "integral", "statistics", "filter", "trend", "mold_indicator", "compensation", "proximity", "utility_meter", "generic_thermostat", "generic_hygrostat"].includes(next) && firstNumber) draft.sourceCapabilityIds = [firstNumber];
                if (["group", "bayesian", "history_stats", "template", "alert"].includes(next) && firstBoolean) draft.sourceCapabilityIds = [firstBoolean];
                if (["generic_thermostat", "generic_hygrostat"].includes(next) && firstSwitch) draft.actuatorCapabilityId = firstSwitch;
                if (next === "times_of_day") draft.options = "06:00, 18:00";
                if (next === "workday") draft.options = "mon, tue, wed, thu, fri";
                if (next === "holiday") draft.options = new Date().toISOString().slice(0, 10);
                if (next === "timer") draft.initialNumber = "300";
                if (next === "generic_thermostat") draft.initialNumber = "21";
                if (next === "generic_hygrostat") draft.initialNumber = "55";
                setHelperDraft(draft);
                setTemplate(next);
              }}
            >
              {(templates.data ?? []).map((item) => (
                <option value={item.id} key={item.id}>{item.name}</option>
              ))}
            </select>
          </label>
          <label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">
            Room
            <select
              aria-label="Virtual device room"
              className={fieldClass}
              value={roomId}
              onChange={(event) => setRoomId(event.target.value)}
            >
              {rooms.map((room) => <option value={room.id} key={room.id}>{room.name}</option>)}
            </select>
          </label>
        </div>
        <label className="grid gap-1 text-[10px] font-medium text-[var(--text-muted)]">
          Name <span className="font-normal">optional</span>
          <input
            aria-label="Virtual device name"
            className={fieldClass}
            maxLength={80}
            placeholder={(templates.data ?? []).find((item) => item.id === template)?.name}
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
        </label>
        {helperTemplates.has(template) && <HelperOptionsFields template={template} value={helperDraft} onChange={setHelperDraft} fieldClass={fieldClass} capabilityOptions={helperCapabilities} />}
        <button
          className="mt-1 inline-flex min-h-10 items-center justify-center gap-2 rounded-md bg-[var(--accent)] px-4 text-xs font-semibold text-white disabled:cursor-not-allowed disabled:opacity-50"
          disabled={!roomId || !templates.data?.length || createDevice.isPending}
          type="submit"
        >
          <Plus className="size-4" />
          {createDevice.isPending ? "Adding…" : "Add virtual device"}
        </button>
        {createDevice.isError && (
          <p role="alert" className="m-0 text-[10px] text-[var(--danger)]">Couldn’t add that device. Haven kept your current setup unchanged.</p>
        )}
      </form>
      <div className="mt-4 border-t border-[var(--separator)] pt-2">
        {devices.length ? devices.map(({ device, room }) => (
          <div className="flex min-w-0 items-center gap-3 py-2" key={device.id}>
            <span className="min-w-0 flex-1">
              <b className="block truncate text-xs">{device.name}</b>
              <small className="block truncate text-[10px] text-[var(--text-muted)]">{room.name} · Virtual</small>
            </span>
            <button
              aria-label={`Remove ${device.name}`}
              className="grid size-9 shrink-0 place-items-center rounded-md text-[var(--text-muted)] transition hover:bg-[var(--danger-soft)] hover:text-[var(--danger)] focus-visible:outline-2 focus-visible:outline-[var(--accent)] disabled:opacity-40"
              disabled={deleteDevice.isPending}
              onClick={() => {
                if (window.confirm(`Remove ${device.name}? Related test automations will also be removed.`)) {
                  deleteDevice.mutate(device.id);
                }
              }}
              type="button"
            >
              <Trash2 className="size-4" />
            </button>
          </div>
        )) : (
          <p className="m-0 py-4 text-center text-[10px] text-[var(--text-muted)]">No virtual devices. Your real home stays uncluttered.</p>
        )}
      </div>
    </section>
  );
}
