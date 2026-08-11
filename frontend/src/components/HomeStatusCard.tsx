import { Activity, Bell, House, Moon, Plane, ShieldCheck, Thermometer, Wind } from "lucide-react";
import { useTranslation } from "react-i18next";
import { displayValue, roomCapability } from "../domain";
import type { Home, HouseholdContext, Notification } from "../types";

const modePresentation = {
  home: House,
  away: ShieldCheck,
  night: Moon,
  holiday: Plane,
} as const;

export default function HomeStatusCard({
  context,
  home,
  loading,
  notifications,
}: {
  context?: HouseholdContext;
  home: Home;
  loading: boolean;
  notifications: Notification[];
}) {
  const { t } = useTranslation();
  const unread = notifications.filter((notification) => !notification.read).length;
  const occupiedRoom = context?.occupied_rooms
    .map((name) => home.rooms.find((room) => room.name === name))
    .find((room) => room && roomCapability(room, "temperature"));
  const insideRoom = occupiedRoom
    ?? home.rooms.find((room) => room.name !== "Outside" && roomCapability(room, "temperature"));
  const outsideRoom = home.rooms.find((room) => room.name === "Outside");
  const airQuality = home.rooms
    .flatMap((room) => room.devices)
    .flatMap((device) => device.capabilities)
    .find((capability) => capability.kind === "air_quality");
  const highlights = [
    insideRoom && roomCapability(insideRoom, "temperature")
      ? { icon: Thermometer, label: insideRoom.name, value: displayValue(roomCapability(insideRoom, "temperature")) }
      : null,
    outsideRoom && roomCapability(outsideRoom, "temperature")
      ? { icon: Wind, label: t("home.outside"), value: displayValue(roomCapability(outsideRoom, "temperature")) }
      : null,
    airQuality
      ? { icon: Activity, label: t("home.airQuality"), value: displayValue(airQuality) }
      : null,
    unread > 0
      ? { icon: Bell, label: t("home.alert", { count: unread }), value: String(unread) }
      : null,
  ].filter((highlight): highlight is NonNullable<typeof highlight> => Boolean(highlight));
  const headline = unread > 0
    ? t("home.attention", { count: unread })
    : context?.mode === "away"
      ? t("home.secureAway")
      : t("home.settled");
  const mode = context?.mode ?? "home";
  const ModeIcon = modePresentation[mode];

  return (
    <section className="overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
      <div className="flex items-start gap-3 p-4 sm:p-5">
        <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface-muted)] text-[var(--text-muted)]">
          <ModeIcon className="size-5" />
        </span>
        <div className="min-w-0 flex-1">
          <div className="mb-1 flex flex-wrap items-center gap-2">
            <span className="text-[9px] font-bold uppercase tracking-[.12em] text-[var(--text-muted)]">{t("home.homeState")}</span>
            <span className="rounded-full bg-emerald-500/10 px-2 py-0.5 text-[8px] font-semibold text-emerald-500">{t(`home.mode.${mode}`)}</span>
          </div>
          <h2 className="m-0 text-lg font-semibold tracking-[-.025em]">{loading ? t("home.reading") : headline}</h2>
          <p className="m-0 mt-1 max-w-2xl text-[11px] leading-5 text-[var(--text-muted)]">
            {context?.evidence ?? t("home.contextFallback")}
          </p>
        </div>
      </div>
      {highlights.length > 0 && (
        <dl className="grid grid-cols-2 border-t border-[var(--separator)] sm:flex">
          {highlights.map(({ icon: Icon, label, value }) => (
            <div className="flex min-w-0 items-center gap-2 border-[var(--separator)] px-4 py-3 [&:nth-child(even)]:max-sm:border-l [&:nth-child(n+3)]:max-sm:border-t sm:flex-1 sm:border-r sm:last:border-r-0" key={label}>
              <Icon className="size-3.5 shrink-0 text-[var(--text-muted)]" />
              <div className="min-w-0">
                <dd className="m-0 truncate text-xs font-semibold capitalize">{value}</dd>
                <dt className="truncate text-[8px] text-[var(--text-muted)]">{label}</dt>
              </div>
            </div>
          ))}
        </dl>
      )}
    </section>
  );
}
