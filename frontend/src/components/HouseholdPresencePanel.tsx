import { Radio, UserRoundCheck } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useHouseholdContextQuery } from "../queries/useHouseholdContextQuery";
import SectionTitle from "./SectionTitle";

const presenceTone = {
  home: "bg-emerald-500",
  away: "bg-[var(--text-subtle)]",
  unknown: "bg-amber-500",
} as const;

export default function HouseholdPresencePanel() {
  const { t } = useTranslation();
  const { data: context, isLoading } = useHouseholdContextQuery();

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] settings-section [padding:16px_18px] max-[720px]:[padding:13px]">
      <SectionTitle title={t("settings.presence")} />
      <p className="mb-3 text-[11px] leading-5 text-[var(--text-muted)]">
        {t("settings.presenceHelp")}
      </p>
      {isLoading ? (
        <div className="flex items-center gap-2 border-t border-[var(--separator)] py-4 text-[11px] text-[var(--text-muted)]">
          <Radio className="size-3.5 animate-pulse" />
          {t("settings.presenceChecking")}
        </div>
      ) : context?.people.length ? (
        <div className="divide-y divide-[var(--separator)] border-t border-[var(--separator)]">
          {context.people.map((person) => (
            <div key={person.id} className="flex min-w-0 items-center gap-3 py-3">
              <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--text-muted)]">
                <UserRoundCheck className="size-4" />
              </span>
              <div className="min-w-0 flex-1">
                <div className="flex items-center gap-2">
                  <b className="truncate text-xs">{person.name}</b>
                  <span className={`size-1.5 shrink-0 rounded-full ${presenceTone[person.state]}`} />
                </div>
                <small className="mt-0.5 block truncate text-[10px] text-[var(--text-muted)]">
                  {person.source ?? t(`settings.presenceState.${person.state}`)}
                </small>
              </div>
              <span className="shrink-0 text-[9px] font-semibold uppercase tracking-[0.08em] text-[var(--text-muted)]">
                {t(`settings.presenceState.${person.state}`)}
              </span>
            </div>
          ))}
        </div>
      ) : (
        <div className="border-t border-[var(--separator)] py-4 text-[11px] leading-5 text-[var(--text-muted)]">
          {t("settings.presenceEmpty")}
        </div>
      )}
    </section>
  );
}
