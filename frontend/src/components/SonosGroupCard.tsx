import { ChevronDown, ChevronUp, Pause, Play, SkipBack, SkipForward, Speaker, Unlink } from "lucide-react";
import { useState } from "react";
import { useSonosGroupCommand } from "../queries/useSonosGroupCommand";
import { useSonosGrouping } from "../queries/useSonosGrouping";
import type { Device, SonosGroupSummary, SonosPlayerSummary } from "../types";
import DeviceCapabilityControl from "./DeviceCapabilityControl";
import SonosQueue from "./SonosQueue";

const controlKinds = new Set(["media_volume", "media_muted", "audio_bass", "audio_treble", "audio_loudness", "audio_night_sound", "audio_speech_enhancement", "media_crossfade", "media_play_mode"]);

export default function SonosGroupCard({ group, players, devices, groups }: { group: SonosGroupSummary; players: SonosPlayerSummary[]; devices: Device[]; groups: SonosGroupSummary[] }) {
  const command = useSonosGroupCommand();
  const grouping = useSonosGrouping();
  const [showQueue, setShowQueue] = useState(false);
  const memberIds = new Set(group.member_ids);
  const members = players.filter((player) => memberIds.has(player.id));
  const coordinator = deviceFor(devices, group.coordinator_id);
  const state = coordinator?.capabilities.find((capability) => capability.kind === "media_state");
  const title = capabilityText(coordinator, "media_title");
  const artist = capabilityText(coordinator, "media_artist");
  const album = capabilityText(coordinator, "media_album");
  const playing = ["play", "playing", "transitioning"].includes(String(state?.value).toLowerCase());
  const pending = command.isPending || grouping.isPending;
  const buttonClass = "grid size-9 shrink-0 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface)] text-[var(--text-muted)] transition hover:text-[var(--text)] disabled:opacity-40";

  return <article className="min-w-0 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
    <header className="flex min-w-0 items-start gap-3 p-4">
      <span className="grid size-11 shrink-0 place-items-center rounded-xl bg-[var(--accent-soft)] text-[var(--accent)]"><Speaker className="size-5" /></span>
      <div className="min-w-0 flex-1"><div className="flex min-w-0 items-center justify-between gap-2"><h3 className="m-0 truncate text-sm font-semibold">{group.name}</h3><span className="shrink-0 text-[8px] font-medium text-[var(--text-muted)]">{members.length} {members.length === 1 ? "room" : "rooms"}</span></div><p className="m-0 mt-1 truncate text-[10px] font-medium">{title ?? "Ready to play"}</p><p className="m-0 mt-0.5 truncate text-[8px] text-[var(--text-muted)]">{[artist, album].filter(Boolean).join(" · ") || members.map((player) => player.name).join(" + ")}</p></div>
    </header>
    <div className="flex min-w-0 items-center gap-2 border-y border-[var(--separator)] px-4 py-3">
      <button aria-label={`${group.name} previous`} className={buttonClass} disabled={pending} onClick={() => command.mutate({ groupId: group.id, command: { type: "previous" } })} type="button"><SkipBack className="size-3.5" /></button>
      <button aria-label={`${group.name} ${playing ? "pause" : "play"}`} className={`${buttonClass} border-[var(--accent)] bg-[var(--accent)] text-white hover:text-white`} disabled={pending} onClick={() => command.mutate({ groupId: group.id, command: { type: playing ? "pause" : "play" } })} type="button">{playing ? <Pause className="size-3.5" /> : <Play className="size-3.5 fill-current" />}</button>
      <button aria-label={`${group.name} next`} className={buttonClass} disabled={pending} onClick={() => command.mutate({ groupId: group.id, command: { type: "next" } })} type="button"><SkipForward className="size-3.5" /></button>
      <span className="min-w-0 flex-1" />
      <button aria-expanded={showQueue} className="inline-flex min-h-9 shrink-0 items-center gap-1 rounded-lg px-2 text-[9px] font-semibold text-[var(--text-muted)] hover:bg-[var(--surface-muted)] hover:text-[var(--text)]" onClick={() => setShowQueue((value) => !value)} type="button">Queue {showQueue ? <ChevronUp className="size-3" /> : <ChevronDown className="size-3" />}</button>
    </div>
    <div className="grid min-w-0 gap-px bg-[var(--separator)]">{members.map((player) => {
      const device = deviceFor(devices, player.id);
      const controls = device?.capabilities.filter((capability) => capability.writable && controlKinds.has(capability.kind)) ?? [];
      return <section className="min-w-0 bg-[var(--surface)] p-4" aria-label={`${player.name} controls`} key={player.id}><div className="flex min-w-0 items-center gap-2"><span className={`size-1.5 shrink-0 rounded-full ${device?.available ? "bg-emerald-500" : "bg-[var(--text-muted)]"}`} /><div className="min-w-0 flex-1"><b className="block truncate text-[10px]">{player.name}</b><small className="block truncate text-[8px] text-[var(--text-muted)]">{player.model ?? "Sonos player"}{player.coordinator ? " · coordinator" : ""}</small></div>{!player.coordinator && <button aria-label={`Separate ${player.name}`} className="grid size-8 shrink-0 place-items-center rounded-lg text-[var(--text-muted)] hover:bg-[var(--surface-muted)] hover:text-[var(--danger)]" disabled={pending} onClick={() => grouping.mutate({ playerId: player.id, input: { type: "unjoin" } })} type="button"><Unlink className="size-3.5" /></button>}</div>{device && controls.length > 0 && <div className="mt-3 flex min-w-0 flex-wrap items-center gap-2">{controls.map((capability) => <DeviceCapabilityControl capability={capability} device={device} key={capability.id} />)}</div>}</section>;
    })}</div>
    {groups.length > 1 && <label className="flex min-w-0 items-center gap-3 border-t border-[var(--separator)] px-4 py-3 text-[9px] text-[var(--text-muted)]"><span className="shrink-0">Move coordinator to</span><select aria-label={`Move ${group.name} coordinator`} className="min-h-9 min-w-0 flex-1 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-2 text-[9px] text-[var(--text)]" defaultValue="" disabled={pending} onChange={(event) => { if (event.target.value) grouping.mutate({ playerId: group.coordinator_id, input: { type: "join", coordinator_id: event.target.value } }); event.currentTarget.value = ""; }}><option value="">Choose another group</option>{groups.filter((candidate) => candidate.id !== group.id).map((candidate) => <option key={candidate.id} value={candidate.coordinator_id}>{candidate.name}</option>)}</select></label>}
    {showQueue && <div className="border-t border-[var(--separator)] p-3"><SonosQueue groupId={group.id} /></div>}
    {(command.isError || grouping.isError) && <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[9px] text-[var(--danger)]" role="alert">The Sonos system could not apply that change.</p>}
  </article>;
}

function deviceFor(devices: Device[], playerId: string) {
  return devices.find((device) => device.metadata.address === playerId);
}

function capabilityText(device: Device | undefined, kind: string) {
  const value = device?.capabilities.find((capability) => capability.kind === kind)?.value;
  return typeof value === "string" && value.trim() ? value : null;
}
