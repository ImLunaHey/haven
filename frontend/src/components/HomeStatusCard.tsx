import { Activity, Bell, House, Moon, Plane, ShieldCheck, Thermometer, Wind } from "lucide-react";
import { useTranslation } from "react-i18next";
import { AIR_QUALITY_LEVELS, airQualityLevel, normalizeAirQuality } from "./airQualityLevels";
import { displayValue } from "../domain";
import type { Capability, Home, HouseholdContext, Notification, Room } from "../types";

const modePresentation = {
  home: House,
  away: ShieldCheck,
  night: Moon,
  holiday: Plane,
} as const;

function isIndoorRoom(home: Home, room: Room) {
  const area = home.areas.find((candidate) => candidate.id === room.area_id)?.name.toLowerCase();
  return room.name.toLowerCase() !== "outside" && area !== "outside" && area !== "exterior";
}

function availableRoomCapability(room: Room, kind: Capability["kind"]) {
  return room.devices
    .filter((device) => device.available)
    .flatMap((device) => device.capabilities)
    .find((capability) => capability.kind === kind);
}

function averageIndoorTemperature(home: Home) {
  const roomReadings = home.rooms
    .filter((room) => isIndoorRoom(home, room))
    .map((room) => room.devices
      .filter((device) => device.available)
      .flatMap((device) => device.capabilities)
      .filter((capability) => capability.kind === "temperature" && typeof capability.value === "number"))
    .filter((readings) => readings.length > 0)
    .map((readings) => ({
      value: readings.reduce((sum, reading) => sum + (reading.value as number), 0) / readings.length,
      unit: readings[0].unit ?? "",
    }));
  if (roomReadings.length === 0) return null;
  return {
    value: roomReadings.reduce((sum, reading) => sum + reading.value, 0) / roomReadings.length,
    unit: roomReadings[0].unit,
  };
}

function worstIndoorAirQuality(home: Home): Capability | null {
  const rank = new Map(AIR_QUALITY_LEVELS.map((level, index) => [level.id, index]));
  const readings = home.rooms
    .filter((room) => isIndoorRoom(home, room))
    .flatMap((room) => room.devices)
    .filter((device) => device.available)
    .flatMap((device) => device.capabilities)
    .filter((capability) => capability.kind === "air_quality" && typeof capability.value === "string");
  return readings.reduce<Capability | null>((worst, reading) => {
    if (!worst) return reading;
    const readingRank = rank.get(normalizeAirQuality(reading.value as string)) ?? -1;
    const worstRank = rank.get(normalizeAirQuality(worst.value as string)) ?? -1;
    return readingRank > worstRank ? reading : worst;
  }, null);
}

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
  const indoorTemperature = averageIndoorTemperature(home);
  const outsideRoom = home.rooms.find((room) => room.name === "Outside");
  const outsideTemperature = outsideRoom
    ? availableRoomCapability(outsideRoom, "temperature")
    : undefined;
  const airQuality = worstIndoorAirQuality(home);
  const highlights = [
    indoorTemperature
      ? { icon: Thermometer, label: t("home.indoorAverage"), value: `${indoorTemperature.value.toFixed(1)}${indoorTemperature.unit}` }
      : null,
    outsideTemperature
      ? { icon: Wind, label: t("home.outside"), value: displayValue(outsideTemperature) }
      : null,
    airQuality
      ? { icon: Activity, label: t("home.airQualityWorst"), value: airQualityLevel(String(airQuality.value)).label }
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
