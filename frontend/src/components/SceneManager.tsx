import { ChevronRight, Film, Pencil, Plus, Trash2 } from "lucide-react";
import { useState } from "react";
import type { AppData } from "../appTypes";
import type { Scene } from "../types";
import { useActivateScene } from "../queries/useActivateScene";
import { useDeleteScene } from "../queries/useDeleteScene";
import SceneEditor from "./SceneEditor";

export default function SceneManager({ data }: { data: AppData }) {
  const activate = useActivateScene();
  const remove = useDeleteScene();
  const [editor, setEditor] = useState<{ open: boolean; scene?: Scene }>({ open: false });

  return <section aria-labelledby="scenes-title" className="panel overflow-hidden p-0!">
    <header className="flex items-center justify-between gap-3 border-b border-[var(--separator)] p-4"><div><h2 className="m-0 text-sm font-semibold" id="scenes-title">Scenes</h2><p className="m-0 mt-1 text-[10px] text-[var(--text-muted)]">Coordinated states you can run directly or use inside automations.</p></div><button className="inline-flex min-h-9 shrink-0 items-center gap-1.5 rounded-lg bg-[var(--accent)] px-3 text-[10px] font-semibold text-white" onClick={() => setEditor({ open: !editor.open })} type="button"><Plus className="size-3.5" />New scene</button></header>
    {editor.open && <div className="border-b border-[var(--separator)] p-4"><SceneEditor key={editor.scene?.id ?? "new"} data={data} scene={editor.scene} onClose={() => setEditor({ open: false })} /></div>}
    <div className="scene-page p-4">
      {data.scenes.map((scene, index) => <article key={scene.id}><button aria-label={`Activate ${scene.name}`} className="scene-activate" disabled={activate.isPending} onClick={() => activate.mutate(scene.id)}><span className={`scene-icon s${index % 4}`}><Film /></span><div><h3 className="m-0 text-xs font-semibold">{scene.name}</h3><p>{scene.actions.length} coordinated actions</p></div><ChevronRight /></button><div className="scene-controls"><button aria-label={`Edit ${scene.name}`} className="icon-action" onClick={() => setEditor({ open: true, scene })}><Pencil /></button><button aria-label={`Delete ${scene.name}`} className="icon-action" disabled={remove.isPending && remove.variables === scene.id} onClick={() => window.confirm(`Delete ${scene.name}?`) && remove.mutate(scene.id)}><Trash2 /></button></div></article>)}
      {!data.scenes.length && <p className="m-0 px-3 py-6 text-center text-[10px] text-[var(--text-muted)]">No scenes yet. Create one to coordinate several devices at once.</p>}
    </div>
    {remove.error && <p className="m-0 border-t border-[var(--separator)] p-3 text-[10px] text-[var(--danger)]" role="alert">This scene is still used by an automation, so Haven kept it safe.</p>}
  </section>;
}
