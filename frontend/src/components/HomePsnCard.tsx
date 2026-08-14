import { ChevronRight, Circle, Gamepad2, ShieldCheck, Sparkles, Trophy } from "lucide-react";
import { useManager } from "@lucid-softworks/dialog-manager";
import { useTranslation } from "react-i18next";
import { usePsnOverviewQuery } from "../queries/usePsnOverviewQuery";
import PsnActivityModal from "./PsnActivityModal";
import { openHavenDialog } from "../dialogs";

function lastOnlineLabel(value: string | null, locale: string) {
  if (!value) return null;
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return null;
  return new Intl.DateTimeFormat(locale, {
    dateStyle: "medium",
    timeStyle: "short",
  }).format(date);
}

export default function HomePsnCard() {
  const dialogs = useManager();
  const { t, i18n } = useTranslation();
  const activity = usePsnOverviewQuery();
  if (activity.isPending || activity.isError || !activity.data) return null;

  const overview = activity.data;
  const locale = i18n.resolvedLanguage ?? "en-GB";
  const lastOnline = lastOnlineLabel(overview.last_online, locale);
  const trophyCount = overview.bronze_trophies
    + overview.silver_trophies
    + overview.gold_trophies
    + overview.platinum_trophies;
  const state = !overview.available
    ? "reconnecting"
    : overview.online
      ? "online"
      : "offline";
  const headline = overview.current_game
    ?? (overview.online ? t("home.psnOnline") : t("home.psnNotPlaying"));
  const detail = overview.current_game
    ? [overview.active_platform, t("home.psnPlaying")].filter(Boolean).join(" · ")
    : overview.online && overview.active_platform
      ? overview.active_platform
      : lastOnline
        ? t("home.psnLastOnline", { value: lastOnline })
        : t("home.psnNoRecentActivity");
  const openDetails = () => {
    openHavenDialog(dialogs, {
      id: "psn-activity",
      ariaLabel: t("home.psnActivity"),
      size: "lg",
      render: (close) => <PsnActivityModal onClose={close} overview={overview} />,
    });
  };

  return (
    <>
      <section aria-label={t("home.psnActivity")} className="group relative mt-3 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm transition-colors hover:bg-[var(--surface-muted)]">
        <button aria-label={t("home.psnOpenDetails")} className="absolute inset-0 z-1 cursor-pointer rounded-xl border-0 bg-transparent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-[var(--accent)]" onClick={openDetails} type="button" />
        <ChevronRight className="pointer-events-none absolute right-3 top-3 size-3.5 text-[var(--text-subtle)] transition-transform group-hover:translate-x-0.5" />
        <div className="pointer-events-none flex flex-col gap-4 p-4 sm:flex-row sm:items-center sm:p-5">
          <span className="grid size-11 shrink-0 place-items-center rounded-xl bg-indigo-500/10 text-indigo-500">
            <Gamepad2 className="size-5" />
          </span>
          <div className="min-w-0 flex-1">
            <div className="mb-1 flex flex-wrap items-center gap-2">
              <p className="m-0 text-[9px] font-bold uppercase tracking-[.12em] text-[var(--text-muted)]">{t("home.psnActivity")}</p>
              <span className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[8px] font-semibold ${state === "online" ? "bg-emerald-500/10 text-emerald-500" : state === "reconnecting" ? "bg-amber-500/10 text-amber-500" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>
                <Circle className="size-1.5 fill-current" />{t(`home.psnState.${state}`)}
              </span>
              <span className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[8px] font-semibold ${overview.playstation_plus ? "bg-amber-500/10 text-amber-600" : "bg-[var(--surface-muted)] text-[var(--text-subtle)]"}`}>
                <ShieldCheck className="size-2.5" />{overview.playstation_plus ? t("home.psnPlusCardActive") : t("home.psnPlusCardInactive")}
              </span>
            </div>
            <h2 className="m-0 truncate text-base font-semibold tracking-[-.02em]">{headline}</h2>
            <p className="m-0 mt-1 truncate text-[10px] text-[var(--text-muted)]">{overview.online_id} · {detail}</p>
          </div>

          <dl className="grid grid-cols-2 gap-x-5 gap-y-3 border-t border-[var(--separator)] pt-4 sm:grid-cols-4 sm:border-l sm:border-t-0 sm:pl-5 sm:pt-0">
            <div>
              <dt className="text-[8px] text-[var(--text-muted)]">{t("home.psnTrophyLevel")}</dt>
              <dd className="m-0 mt-0.5 flex items-center gap-1 text-xs font-semibold"><Trophy className="size-3 text-amber-500" />{overview.trophy_level ?? "—"}</dd>
            </div>
            <div>
              <dt className="text-[8px] text-[var(--text-muted)]">{t("home.psnProgress")}</dt>
              <dd className="m-0 mt-0.5 text-xs font-semibold">{overview.trophy_progress}%</dd>
            </div>
            <div>
              <dt className="text-[8px] text-[var(--text-muted)]">{t("home.psnTrophies")}</dt>
              <dd className="m-0 mt-0.5 flex items-center gap-1 text-xs font-semibold"><Sparkles className="size-3 text-indigo-500" />{trophyCount}</dd>
            </div>
            <div>
              <dt className="text-[8px] text-[var(--text-muted)]">{t("home.psnConsoles")}</dt>
              <dd className="m-0 mt-0.5 text-xs font-semibold">{overview.registered_console_count}</dd>
            </div>
          </dl>
        </div>
      </section>
    </>
  );
}
