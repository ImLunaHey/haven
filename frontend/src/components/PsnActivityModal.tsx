import { Circle, Clock3, Gamepad2, ShieldCheck, Trophy, Tv, X } from "lucide-react";
import { useEffect } from "react";
import { useTranslation } from "react-i18next";
import type { PsnOverview } from "../types";

function formatDateTime(value: string | null, locale: string) {
  if (!value) return null;
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return null;
  return new Intl.DateTimeFormat(locale, {
    dateStyle: "long",
    timeStyle: "short",
  }).format(date);
}

export default function PsnActivityModal({ overview, onClose }: { overview: PsnOverview; onClose: () => void }) {
  const { t, i18n } = useTranslation();
  const locale = i18n.resolvedLanguage ?? "en-GB";
  const lastOnline = formatDateTime(overview.last_online, locale);
  const updatedAt = formatDateTime(overview.updated_at, locale);
  const latestTrophyAt = formatDateTime(overview.latest_trophy?.earned_at ?? null, locale);
  const state = !overview.available ? "reconnecting" : overview.online ? "online" : "offline";
  const totalTrophies = overview.bronze_trophies
    + overview.silver_trophies
    + overview.gold_trophies
    + overview.platinum_trophies;
  const trophyType = overview.latest_trophy
    ? ({
        bronze: t("home.psnBronze"),
        silver: t("home.psnSilver"),
        gold: t("home.psnGold"),
        platinum: t("home.psnPlatinum"),
      }[overview.latest_trophy.trophy_type] ?? overview.latest_trophy.trophy_type)
    : null;

  useEffect(() => {
    const closeOnEscape = (event: KeyboardEvent) => event.key === "Escape" && onClose();
    window.addEventListener("keydown", closeOnEscape);
    return () => window.removeEventListener("keydown", closeOnEscape);
  }, [onClose]);

  return (
    <div className="fixed inset-0 z-70 grid place-items-center p-4 max-sm:items-end max-sm:p-0" role="presentation">
      <button aria-label={t("home.psnCloseDetails")} className="absolute inset-0 border-0 bg-black/55 backdrop-blur-[3px]" onClick={onClose} type="button" />
      <section aria-labelledby="psn-activity-detail-title" aria-modal="true" className="relative z-1 max-h-[92vh] w-full max-w-2xl overflow-y-auto rounded-2xl border border-[var(--separator)] bg-[var(--surface)] shadow-2xl max-sm:max-h-[94vh] max-sm:rounded-b-none" role="dialog">
        <header className="sticky top-0 z-2 flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] p-4 backdrop-blur-lg sm:p-5">
          <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-indigo-500/10 text-indigo-500"><Gamepad2 className="size-5" /></span>
          <div className="min-w-0 flex-1">
            <h2 className="m-0 truncate text-base font-semibold" id="psn-activity-detail-title">{t("home.psnActivity")}</h2>
            <p className="m-0 mt-0.5 truncate text-[10px] text-[var(--text-muted)]">{overview.online_id}</p>
          </div>
          <span className={`inline-flex items-center gap-1 rounded-full px-2 py-1 text-[8px] font-semibold ${state === "online" ? "bg-emerald-500/10 text-emerald-500" : state === "reconnecting" ? "bg-amber-500/10 text-amber-500" : "bg-[var(--surface-muted)] text-[var(--text-muted)]"}`}>
            <Circle className="size-1.5 fill-current" />{t(`home.psnState.${state}`)}
          </span>
          <button aria-label={t("home.psnClose")} className="grid size-9 shrink-0 place-items-center rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={onClose} type="button"><X className="size-4" /></button>
        </header>

        <div className="grid gap-4 p-4 sm:p-5">
          <section className="rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4">
            <p className="m-0 text-[9px] font-bold uppercase tracking-[.12em] text-[var(--text-muted)]">{overview.available ? t("home.psnCurrentActivity") : t("home.psnLastReportedActivity")}</p>
            <h3 className="m-0 mt-2 text-xl font-semibold tracking-[-.03em]">{overview.current_game ?? (overview.online ? t("home.psnOnline") : t("home.psnNotPlaying"))}</h3>
            <p className="m-0 mt-1 flex flex-wrap items-center gap-x-2 gap-y-1 text-[10px] text-[var(--text-muted)]">
              {overview.active_platform && <span className="inline-flex items-center gap-1"><Tv className="size-3" />{overview.active_platform}</span>}
              {lastOnline && <span className="inline-flex items-center gap-1"><Clock3 className="size-3" />{t("home.psnLastOnline", { value: lastOnline })}</span>}
            </p>
          </section>

          {overview.latest_trophy && (
            <section aria-labelledby="psn-latest-trophy-title" className="overflow-hidden rounded-xl border border-[var(--separator)]">
              <div className="flex gap-4 p-4">
                <span className="grid size-16 shrink-0 place-items-center overflow-hidden rounded-xl bg-amber-500/10 text-amber-500">
                  {overview.latest_trophy.icon_url
                    ? <img alt="" className="size-full object-cover" src={overview.latest_trophy.icon_url} />
                    : <Trophy className="size-7" />}
                </span>
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <p className="m-0 text-[9px] font-bold uppercase tracking-[.12em] text-[var(--text-muted)]" id="psn-latest-trophy-title">{t("home.psnLatestTrophy")}</p>
                    <span className="rounded-full bg-amber-500/10 px-2 py-0.5 text-[8px] font-semibold text-amber-600">{trophyType}</span>
                  </div>
                  <h3 className="m-0 mt-1.5 text-base font-semibold">{overview.latest_trophy.name}</h3>
                  <p className="m-0 mt-0.5 text-[10px] text-[var(--text-muted)]">{[overview.latest_trophy.game_name, overview.latest_trophy.platform].filter(Boolean).join(" · ")}</p>
                  {overview.latest_trophy.detail && <p className="m-0 mt-2 text-[10px] leading-relaxed text-[var(--text-muted)]">{overview.latest_trophy.detail}</p>}
                </div>
              </div>
              <div className="flex flex-wrap items-center gap-x-3 gap-y-1 border-t border-[var(--separator)] bg-[var(--surface-muted)] px-4 py-2.5 text-[9px] text-[var(--text-muted)]">
                {latestTrophyAt && <span className="inline-flex items-center gap-1"><Clock3 className="size-3" />{t("home.psnEarnedAt", { value: latestTrophyAt })}</span>}
                {overview.latest_trophy.earned_rate && <span>{t("home.psnEarnedRate", { value: overview.latest_trophy.earned_rate })}</span>}
              </div>
            </section>
          )}

          <section aria-labelledby="psn-trophies-title" className="rounded-xl border border-[var(--separator)] p-4">
            <div className="flex items-center justify-between gap-3">
              <div>
                <p className="m-0 text-[9px] font-bold uppercase tracking-[.12em] text-[var(--text-muted)]" id="psn-trophies-title">{t("home.psnTrophyCabinet")}</p>
                <p className="m-0 mt-1 text-sm font-semibold">{t("home.psnTrophyTotal", { count: totalTrophies })}</p>
              </div>
              <span className="grid size-10 place-items-center rounded-xl bg-amber-500/10 text-amber-500"><Trophy className="size-5" /></span>
            </div>
            <dl className="mt-4 grid grid-cols-2 gap-2 sm:grid-cols-4">
              {[
                [t("home.psnPlatinum"), overview.platinum_trophies, "text-sky-400"],
                [t("home.psnGold"), overview.gold_trophies, "text-amber-400"],
                [t("home.psnSilver"), overview.silver_trophies, "text-slate-300"],
                [t("home.psnBronze"), overview.bronze_trophies, "text-orange-500"],
              ].map(([label, value, tone]) => (
                <div className="rounded-lg bg-[var(--surface-muted)] p-3" key={String(label)}>
                  <dt className="text-[8px] text-[var(--text-muted)]">{label}</dt>
                  <dd className={`m-0 mt-1 text-lg font-semibold ${tone}`}>{value}</dd>
                </div>
              ))}
            </dl>
            <div className="mt-4 grid gap-3 sm:grid-cols-[1fr_auto] sm:items-end">
              <div>
                <div className="mb-1.5 flex items-center justify-between gap-2 text-[9px]"><span className="text-[var(--text-muted)]">{t("home.psnLevelProgress")}</span><b>{overview.trophy_progress}%</b></div>
                <div className="h-1.5 overflow-hidden rounded-full bg-[var(--surface-muted)]"><i className="block h-full rounded-full bg-indigo-500" style={{ width: `${Math.min(100, Math.max(0, overview.trophy_progress))}%` }} /></div>
              </div>
              <p className="m-0 text-[10px] text-[var(--text-muted)]">{t("home.psnTrophyLevel")} <b className="text-sm text-[var(--text)]">{overview.trophy_level ?? "—"}</b></p>
            </div>
          </section>

          <dl className="grid grid-cols-2 gap-3">
            <div className="rounded-xl border border-[var(--separator)] p-4">
              <dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><ShieldCheck className="size-3.5" />{t("home.psnMembership")}</dt>
              <dd className="m-0 mt-1 text-sm font-semibold">{overview.playstation_plus ? t("home.psnPlusActive") : t("home.psnPlusInactive")}</dd>
            </div>
            <div className="rounded-xl border border-[var(--separator)] p-4">
              <dt className="flex items-center gap-1.5 text-[9px] text-[var(--text-muted)]"><Gamepad2 className="size-3.5" />{t("home.psnRegisteredConsoles")}</dt>
              <dd className="m-0 mt-1 text-sm font-semibold">{overview.registered_console_count}</dd>
            </div>
          </dl>

          <div className="rounded-xl bg-indigo-500/8 p-4 text-[10px] leading-relaxed text-[var(--text-muted)]">
            <b className="block text-[var(--text)]">{t("home.psnAccountActivity")}</b>
            {t("home.psnAccountActivityHelp")}
          </div>

          {updatedAt && <p className="m-0 text-center text-[8px] text-[var(--text-subtle)]">{t("home.psnUpdated", { value: updatedAt })}</p>}
        </div>
      </section>
    </div>
  );
}
