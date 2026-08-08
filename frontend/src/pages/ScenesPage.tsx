import { useState } from "react";
import { ChevronRight, Film, Pencil, Plus, Trash2 } from "lucide-react";
import type { AppData } from "../appTypes";
import type { Scene } from "../types";
import Page from "../components/Page";
import SceneEditor from "../components/SceneEditor";
import { useActivateScene } from "../queries/useActivateScene";
import { useDeleteScene } from "../queries/useDeleteScene";

export default function ScenesPage({ data }: { data: AppData }) {
  const activate = useActivateScene();
  const remove = useDeleteScene();
  const [editor, setEditor] = useState<{ open: boolean; scene?: Scene }>({ open: false });

  return (
    <Page title="Scenes" sub="Coordinated states for the moments that matter">
      <div className="page-actions">
        <button className="primary" onClick={() => setEditor({ open: !editor.open })}>
          <Plus /> New scene
        </button>
      </div>
      {editor.open && (
        <SceneEditor
          key={editor.scene?.id ?? "new"}
          data={data}
          scene={editor.scene}
          onClose={() => setEditor({ open: false })}
        />
      )}
      <div className="scene-page">
        {data.scenes.map((scene, index) => (
          <article key={scene.id}>
            <button
              className="scene-activate"
              disabled={activate.isPending}
              onClick={() => activate.mutate(scene.id)}
              aria-label={`Activate ${scene.name}`}
            >
              <span className={`scene-icon s${index % 4}`}><Film /></span>
              <div>
                <h2>{scene.name}</h2>
                <p>{scene.actions.length} coordinated actions</p>
              </div>
              <ChevronRight />
            </button>
            <div className="scene-controls">
              <button className="icon-action" onClick={() => setEditor({ open: true, scene })} aria-label={`Edit ${scene.name}`}>
                <Pencil />
              </button>
              <button
                className="icon-action"
                disabled={remove.isPending && remove.variables === scene.id}
                onClick={() => window.confirm(`Delete ${scene.name}?`) && remove.mutate(scene.id)}
                aria-label={`Delete ${scene.name}`}
              >
                <Trash2 />
              </button>
            </div>
          </article>
        ))}
      </div>
      {remove.error && <p role="alert">This scene is still used by an automation, so Haven kept it safe.</p>}
    </Page>
  );
}
