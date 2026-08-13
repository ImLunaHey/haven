import { ArrowRight, HousePlug, Leaf, Sun, UtilityPole, Zap } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router-dom";
import { formatEnergy, formatPower } from "../energy";
import { useEnergyQuery } from "../queries/useEnergyQuery";

export default function HomeEnergyCard() {
  const { t } = useTranslation();
  const energy = useEnergyQuery();

  if (energy.isPending || energy.isError) return null;

  const overview = energy.data;
  const topLoad = [...overview.devices].sort((left, right) => right.power_w - left.power_w)[0];
  const source = overview.solar_generation_w > 0
    ? { icon: Sun, label: t("home.solarGenerating", { power: formatPower(overview.solar_generation_w) }) }
    : overview.grid_import_w > 0
      ? { icon: UtilityPole, label: t("home.gridImporting", { power: formatPower(overview.grid_import_w) }) }
      : { icon: Leaf, label: t("home.energyBalanced") };
  const SourceIcon = source.icon;

  return (
    <section className="flex min-h-44 flex-col rounded-xl border border-[var(--separator)] bg-[var(--surface)] p-4 shadow-sm sm:p-5">
      <div className="flex items-start gap-3">
        <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-amber-500/10 text-amber-500">
          <Zap className="size-5" />
        </span>
        <div className="min-w-0 flex-1">
          <p className="m-0 text-[9px] font-bold uppercase tracking-[.12em] text-[var(--text-muted)]">{t("home.energyNow")}</p>
          <h2 className="m-0 mt-1 text-xl font-semibold tracking-[-.03em]">{formatPower(overview.home_consumption_w)}</h2>
          <p className="m-0 text-[9px] text-[var(--text-muted)]">
            {overview.estimated_consumption_w > 0
              ? t("home.energyMeasuredEstimated", {
                  measured: formatPower(overview.measured_consumption_w),
                  estimated: formatPower(overview.estimated_consumption_w),
                })
              : t("home.homeConsumption")}
          </p>
        </div>
        <HousePlug className="size-4 text-[var(--text-subtle)]" />
      </div>

      <div className="mt-4 grid grid-cols-2 gap-x-4 gap-y-2 border-t border-[var(--separator)] pt-3 text-[9px] text-[var(--text-muted)]">
        <span className="flex min-w-0 items-center gap-1.5"><SourceIcon className="size-3.5 shrink-0" /><span className="truncate">{source.label}</span></span>
        <span className="truncate text-right">{t("home.energyToday", { energy: overview.energy_today_kwh == null ? "—" : formatEnergy(overview.energy_today_kwh) })}</span>
        {topLoad && <span className="col-span-2 truncate">{t(topLoad.estimated_power_w > 0 ? "home.topEnergyLoadEstimated" : "home.topEnergyLoad", { name: topLoad.name, power: formatPower(topLoad.power_w) })}</span>}
      </div>

      <Link className="mt-auto inline-flex items-center gap-1 self-start pt-3 text-[10px] font-semibold text-[var(--accent)] no-underline" to="/energy">
        {t("home.exploreEnergy")}<ArrowRight className="size-3" />
      </Link>
    </section>
  );
}
