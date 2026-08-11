import { ArrowRight, Sparkles } from "lucide-react";
import { Link } from "react-router-dom";
import { useTranslation } from "react-i18next";
import type { ActivityEntry, Automation } from "../types";

export default function HomeAutomationCard({
  activity,
  automations,
}: {
  activity: ActivityEntry[];
  automations: Automation[];
}) {
  const { t } = useTranslation();
  const enabled = automations.filter((automation) => automation.enabled);
  const latestDecision = activity.find((entry) => entry.kind === "automation");
  const title = enabled.length > 0
    ? t("home.activeAutomation", { count: enabled.length })
    : t("home.readyToAutomate");
  const detail = latestDecision
    ? latestDecision.title
    : enabled.length > 0
      ? t("home.watchingChanges")
      : t("home.addFirstBehaviour");

  return (
    <section className="flex min-h-full items-start gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm sm:p-5">
      <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-emerald-500/10 text-emerald-500">
        <Sparkles className="size-5" />
      </span>
      <div className="min-w-0 flex-1">
        <p className="m-0 text-[9px] font-bold uppercase tracking-[.12em] text-emerald-500">{t("home.handling")}</p>
        <h2 className="m-0 mt-1 text-sm font-semibold">{title}</h2>
        <p className="m-0 mt-1 text-[10px] leading-4 text-[var(--text-muted)]">{detail}</p>
        <Link className="mt-3 inline-flex items-center gap-1 text-[10px] font-semibold text-[var(--accent)] no-underline" to="/automations">
          {enabled.length > 0 ? t("home.seeBehaviours") : t("home.createAutomation")}
          <ArrowRight className="size-3" />
        </Link>
      </div>
    </section>
  );
}
