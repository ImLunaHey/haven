import { Check, Moon, Sparkles, TriangleAlert } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useCamerasQuery } from "../queries/useCamerasQuery";
import { useCreateMediaAutomationPreset } from "../queries/useCreateMediaAutomationPreset";
import { useHomeShellQuery } from "../queries/useHomeShellQuery";
import { useMediaAutomationReadinessQuery } from "../queries/useMediaAutomationReadinessQuery";
import { useMediaQuery } from "../queries/useMediaQuery";

export default function MediaAutomationSetup() {
  const readiness = useMediaAutomationReadinessQuery();
  const shell = useHomeShellQuery();
  const media = useMediaQuery();
  const cameras = useCamerasQuery();
  const install = useCreateMediaAutomationPreset();
  const scenes = useMemo(() => shell.data?.scenes ?? [], [shell.data?.scenes]);
  const players = useMemo(() => media.data?.sessions ?? [], [media.data?.sessions]);
  const [sceneId, setSceneId] = useState("");
  const [attentionSceneId, setAttentionSceneId] = useState("");
  const [deviceName, setDeviceName] = useState("");
  const [cameraId, setCameraId] = useState("");
  useEffect(() => {
    if (!sceneId && scenes[0]) setSceneId(scenes[0].id);
    if (!deviceName && players[0]) setDeviceName(players[0].device_name);
    if (!cameraId && cameras.data?.[0]) setCameraId(cameras.data[0].id);
  }, [cameraId, cameras.data, deviceName, players, sceneId, scenes]);
  const ready = Boolean(readiness.data?.location_configured && sceneId && deviceName);
  const selectedPlayer = players.find((player) => player.device_name === deviceName);
  const canPause = selectedPlayer?.supports_remote_control === true;
  return (
    <section className="mt-4 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)]">
      <div className="flex items-start gap-3 border-b border-[var(--separator)] p-4">
        <span className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]"><Sparkles className="size-4" /></span>
        <div className="min-w-0 flex-1"><h2 className="m-0 text-sm font-semibold">Let the room run itself</h2><p className="m-0 mt-1 text-[10px] leading-relaxed text-[var(--text-muted)]">Dim after sunset when playback starts, restore the exact previous lighting when it stops, and respond when a person is detected outside.</p></div>
      </div>
      <div className="grid grid-cols-2 gap-3 p-4 max-md:grid-cols-1">
        <label className="grid gap-1.5 text-[10px] font-medium">Movie scene<select aria-label="Movie scene" value={sceneId} onChange={(event) => setSceneId(event.target.value)}><option value="">Create a scene first</option>{scenes.map((scene) => <option key={scene.id} value={scene.id}>{scene.name}</option>)}</select></label>
        <label className="grid gap-1.5 text-[10px] font-medium">Media player<select aria-label="Automation media player" value={deviceName} onChange={(event) => setDeviceName(event.target.value)}><option value="">Choose a player</option>{players.map((player) => <option key={player.id} value={player.device_name}>{player.device_name}{player.supports_remote_control ? "" : " · awareness only"}</option>)}</select></label>
        <label className="grid gap-1.5 text-[10px] font-medium">Outside camera <span className="font-normal text-[var(--text-muted)]">optional</span><select aria-label="Automation camera" value={cameraId} onChange={(event) => setCameraId(event.target.value)}><option value="">No camera response</option>{cameras.data?.map((camera) => <option key={camera.id} value={camera.id}>{camera.name}</option>)}</select></label>
        <label className="grid gap-1.5 text-[10px] font-medium">Attention scene <span className="font-normal text-[var(--text-muted)]">optional</span><select aria-label="Attention scene" value={attentionSceneId} onChange={(event) => setAttentionSceneId(event.target.value)}><option value="">Pause and notify only</option>{scenes.map((scene) => <option key={scene.id} value={scene.id}>{scene.name}</option>)}</select></label>
      </div>
      {cameraId && selectedPlayer && !canPause && <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[10px] text-[var(--warning)]">{selectedPlayer.device_name} reports playback to Jellyfin but does not permit remote control. Camera detections can raise the attention scene and notify you, but cannot pause this player.</p>}
      <div className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--separator)] px-4 py-3">
        <p className="m-0 flex items-center gap-1.5 text-[10px] text-[var(--text-muted)]">{readiness.data?.location_configured ? <><Check className="size-3 text-[var(--success)]" /> Sunset is calculated locally</> : <><TriangleAlert className="size-3 text-[var(--warning)]" /> Add household latitude and longitude to haven.toml</>}</p>
        <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600] inline-flex items-center gap-1.5" type="button" disabled={!ready || install.isPending} onClick={() => install.mutate({ scene_id: sceneId, attention_scene_id: attentionSceneId || null, device_name: deviceName || null, camera_id: cameraId || null })}><Moon className="size-3.5" />{install.isPending ? "Installing…" : install.isSuccess ? "Routines installed" : "Automate movie night"}</button>
      </div>
      {install.isError && <p className="m-0 border-t border-[var(--separator)] px-4 py-3 text-[10px] text-[var(--danger)]" role="alert">Haven couldn’t install these routines. Check the scene and household location.</p>}
    </section>
  );
}
