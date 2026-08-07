import { ChevronRight, Film } from "lucide-react";
import { api } from "../api";
import type { Scene } from "../types";
import Page from "../components/Page";
export default function ScenesPage({ scenes }: { scenes: Scene[] }) {
  return (
    <Page title="Scenes" sub="Set the mood with one touch">
      <div className="scene-page">
        {scenes.map((s, i) => (
          <button key={s.id} onClick={() => api.activateScene(s.id)}>
            <span className={`scene-icon s${i}`}>
              <Film />
            </span>
            <div>
              <h2>{s.name}</h2>
              <p>{s.actions.length} coordinated actions</p>
            </div>
            <ChevronRight />
          </button>
        ))}
      </div>
    </Page>
  );
}
