import { Crosshair, House, MapPinned, Pause, Play, Sparkles, Square, Workflow } from "lucide-react";
import { useEffect, useState } from "react";
import { useDeviceCommand } from "../queries/useDeviceCommand";
import { isStringList } from "../capabilityValues";
import type { Capability, Device } from "../types";

const vacuumCommands = [
  ["start", "Start", Play],
  ["pause", "Pause", Pause],
  ["stop", "Stop", Square],
  ["return_home", "Dock", House],
  ["clean_spot", "Spot clean", Sparkles],
  ["locate", "Locate", Crosshair],
] as const;

const mowerCommands = [
  ["start_mowing", "Start mowing", Play],
  ["pause", "Pause", Pause],
  ["dock", "Dock", House],
] as const;

export default function CleanerControls({
  device,
  automationCount,
}: {
  device: Device;
  automationCount: number;
}) {
  const command = useDeviceCommand();
  const vacuumState = device.capabilities.find((capability) => capability.kind === "vacuum_state");
  const mowerState = device.capabilities.find((capability) => capability.kind === "lawn_mower_state");
  const commandCapability = device.capabilities.find((capability) =>
    ["vacuum_command", "lawn_mower_command"].includes(capability.kind),
  );
  const fanSpeed = device.capabilities.find((capability) => capability.kind === "vacuum_fan_speed");
  const areas = device.capabilities.find((capability) => capability.kind === "vacuum_areas");
  const [selectedAreas, setSelectedAreas] = useState<string[]>(
    areas && isStringList(areas.value) ? areas.value : [],
  );
  const selectedAreaSet = new Set(selectedAreas);

  useEffect(() => {
    if (areas && isStringList(areas.value)) setSelectedAreas(areas.value);
  }, [areas]);

  const send = (capability: Capability, value: Capability["value"]) => {
    command.mutate({
      deviceId: device.id,
      capabilityId: capability.id,
      value,
    });
  };
  const disabled = command.isPending || !device.available;
  const state = vacuumState ?? mowerState;
  const commands = vacuumState ? vacuumCommands : mowerCommands;
  const allowedCommands = new Set(commandCapability?.options ?? []);
  const stateLabel = typeof state?.value === "string"
    ? state.value.replaceAll("_", " ")
    : "unknown";

  return (
    <section className="mt-5 overflow-hidden rounded-lg border border-[var(--separator)]" aria-label={`${device.name} cleaner controls`}>
      <div className="flex items-start justify-between gap-4 border-b border-[var(--separator)] px-4 py-3">
        <div>
          <h3 className="m-0 flex items-center gap-2 text-xs font-semibold"><Sparkles className="size-3.5 text-[var(--accent)]" />Autonomous cleaning</h3>
          <p className="m-0 mt-1 text-[9px] text-[var(--text-muted)]">Haven coordinates cleaning around presence, quiet hours, and household mode.</p>
        </div>
        <span className="shrink-0 rounded-full bg-[var(--surface-muted)] px-2.5 py-1 text-[9px] font-semibold capitalize text-[var(--text-muted)]">{stateLabel}</span>
      </div>

      <div className="flex items-center gap-3 border-b border-[var(--separator)] bg-[var(--surface-muted)] px-4 py-3">
        <span className="grid size-8 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]"><Workflow className="size-4" /></span>
        <div className="min-w-0 flex-1">
          <strong className="block text-[11px]">{automationCount ? `${automationCount} active ${automationCount === 1 ? "routine" : "routines"}` : "Ready for a cleaning routine"}</strong>
          <span className="block text-[9px] text-[var(--text-muted)]">Direct controls below are temporary overrides; automations remain the normal operating mode.</span>
        </div>
      </div>

      {commandCapability && (
        <div className="p-4">
          <p className="mb-2 text-[9px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">Manual override</p>
          <div className="flex flex-wrap gap-2" role="group" aria-label="Cleaning commands">
            {commands.filter(([value]) => allowedCommands.has(value)).map(([value, label, Icon]) => (
              <button
                key={value}
                type="button"
                disabled={disabled}
                onClick={() => send(commandCapability, value)}
                className="inline-flex min-h-9 items-center gap-2 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 text-[10px] font-semibold text-[var(--text)] hover:bg-[var(--surface-muted)] disabled:opacity-50"
              >
                <Icon className="size-3.5" />{label}
              </button>
            ))}
          </div>
        </div>
      )}

      {areas && areas.options.length > 0 && (
        <div className="border-t border-[var(--separator)] p-4">
          <div className="mb-2 flex items-center justify-between gap-3">
            <p className="m-0 text-[9px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">Rooms for this run</p>
            <MapPinned className="size-3.5 text-[var(--text-muted)]" />
          </div>
          <div className="flex flex-wrap gap-2">
            {areas.options.map((area) => {
              const selected = selectedAreaSet.has(area);
              return (
                <button
                  key={area}
                  type="button"
                  aria-pressed={selected}
                  onClick={() => setSelectedAreas((current) => selected ? current.filter((value) => value !== area) : [...current, area])}
                  className={`min-h-8 rounded-md border px-3 text-[10px] font-medium ${selected ? "border-[var(--accent)] bg-[var(--accent-soft)] text-[var(--accent)]" : "border-[var(--separator)] bg-[var(--surface)] text-[var(--text-muted)]"}`}
                >
                  {area}
                </button>
              );
            })}
          </div>
          <button
            type="button"
            disabled={disabled || selectedAreas.length === 0}
            onClick={() => send(areas, selectedAreas)}
            className="mt-3 inline-flex min-h-9 items-center gap-2 rounded-md bg-[var(--accent)] px-3.5 text-[10px] font-semibold text-white disabled:opacity-50"
          >
            <Play className="size-3.5" />Clean {selectedAreas.length === 1 ? selectedAreas[0] : `${selectedAreas.length} rooms`}
          </button>
        </div>
      )}

      {fanSpeed && fanSpeed.options.length > 0 && (
        <label className="flex items-center justify-between gap-4 border-t border-[var(--separator)] px-4 py-3 text-[10px] font-medium">
          Cleaning power
          <select
            aria-label={`${device.name} cleaning power`}
            value={typeof fanSpeed.value === "string" ? fanSpeed.value : fanSpeed.options[0]}
            disabled={disabled}
            onChange={(event) => send(fanSpeed, event.target.value)}
            className="min-h-8 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-2.5 text-[10px]"
          >
            {fanSpeed.options.map((option) => <option key={option} value={option}>{option.replaceAll("_", " ")}</option>)}
          </select>
        </label>
      )}

      {command.isError && <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[10px] text-red-500" role="alert">The cleaner did not accept that command. Haven left its last known state unchanged.</p>}
    </section>
  );
}
