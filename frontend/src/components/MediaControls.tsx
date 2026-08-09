import { useEffect, useState } from "react";
import { Pause, Play, SkipBack, SkipForward, Square } from "lucide-react";
import { useMediaCommand } from "../queries/useMediaCommand";
import type { MediaCommand, MediaSession } from "../types";

export default function MediaControls({ session }: { session: MediaSession }) {
  const command = useMediaCommand();
  const [position, setPosition] = useState(session.position_seconds ?? 0);

  useEffect(() => setPosition(session.position_seconds ?? 0), [session.position_seconds]);

  const send = (next: MediaCommand) => command.mutate({ sessionId: session.id, command: next });
  if (!session.supports_remote_control) {
    return <p className="m-0 mt-4 text-[9px] text-[var(--text-muted)]">This player does not accept remote controls.</p>;
  }

  const active = session.state !== "stopped";
  return (
    <div className="mt-4 border-t border-[var(--separator)] pt-3">
      <div className="flex items-center gap-1.5">
        <button type="button" className="grid size-9 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] disabled:opacity-40" onClick={() => send({ type: "previous" })} disabled={!active || command.isPending} aria-label={`Previous on ${session.device_name}`}><SkipBack className="size-3.5" /></button>
        <button type="button" className="grid size-9 place-items-center rounded-md bg-[var(--accent)] text-white disabled:opacity-40" onClick={() => send({ type: session.state === "playing" ? "pause" : "resume" })} disabled={!active || command.isPending} aria-label={`${session.state === "playing" ? "Pause" : "Resume"} ${session.device_name}`}>{session.state === "playing" ? <Pause className="size-4 fill-current" /> : <Play className="size-4 fill-current" />}</button>
        <button type="button" className="grid size-9 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] disabled:opacity-40" onClick={() => send({ type: "stop" })} disabled={!active || command.isPending} aria-label={`Stop ${session.device_name}`}><Square className="size-3 fill-current" /></button>
        <button type="button" className="grid size-9 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] disabled:opacity-40" onClick={() => send({ type: "next" })} disabled={!active || command.isPending} aria-label={`Next on ${session.device_name}`}><SkipForward className="size-3.5" /></button>
        {command.isError && <span className="ml-2 text-[9px] text-red-500">Command failed</span>}
      </div>
      {active && session.duration_seconds != null && session.duration_seconds > 0 && <input className="mt-3 h-1.5 w-full cursor-pointer accent-[var(--accent)]" type="range" min={0} max={session.duration_seconds} value={Math.min(position, session.duration_seconds)} onChange={(event) => setPosition(Number(event.target.value))} onPointerUp={() => send({ type: "seek", position_seconds: position })} onKeyUp={(event) => { if (["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) send({ type: "seek", position_seconds: position }); }} aria-label={`Seek ${session.device_name}`} />}
    </div>
  );
}
