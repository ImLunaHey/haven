import { ArrowUpRight, Film, Moon, ShieldCheck, Sparkles, Sun } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useActivateScene } from "../queries/useActivateScene";
import type { Scene } from "../types";

function sceneIcon(icon: string) {
  const value = icon.toLowerCase();
  if (value.includes("morning") || value.includes("sun")) return Sun;
  if (value.includes("movie") || value.includes("film")) return Film;
  if (value.includes("away") || value.includes("shield")) return ShieldCheck;
  if (value.includes("night") || value.includes("moon")) return Moon;
  return Sparkles;
}

export default function HomeRoutineGrid({ scenes }: { scenes: Scene[] }) {
  const { t } = useTranslation();
  const activate = useActivateScene();

  if (scenes.length === 0) {
    return <p className="m-0 rounded-xl border border-dashed border-[var(--separator)] p-4 text-[11px] text-[var(--text-muted)]">{t("home.noRoutines")}</p>;
  }

  return (
    <div className="grid grid-cols-2 gap-2 lg:grid-cols-4">
      {scenes.slice(0, 4).map((scene) => {
        const Icon = sceneIcon(`${scene.icon} ${scene.name}`);
        return (
          <button
            aria-label={t("home.runRoutine", { name: scene.name })}
            className="group flex min-w-0 items-center gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface)] p-3 text-left shadow-sm transition hover:bg-[var(--surface-hover)] disabled:opacity-50"
            disabled={activate.isPending}
            key={scene.id}
            onClick={() => activate.mutate(scene.id)}
            type="button"
          >
            <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--text-muted)]"><Icon className="size-4" /></span>
            <span className="min-w-0 flex-1">
              <strong className="block truncate text-[11px]">{scene.name}</strong>
              <small className="mt-0.5 block truncate text-[8px] text-[var(--text-muted)]">{scene.actions.length > 0 ? t("home.coordinatedActions", { count: scene.actions.length }) : t("home.ready")}</small>
            </span>
            <ArrowUpRight className="size-3.5 shrink-0 text-[var(--text-subtle)] transition group-hover:text-[var(--accent)]" />
          </button>
        );
      })}
    </div>
  );
}
