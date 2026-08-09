import {
  Activity,
  AirVent,
  Bell,
  Check,
  Film,
  Lightbulb,
  Lock,
  Thermometer,
  Users,
  Wind,
} from "lucide-react";
import { useActivateScene } from "../queries/useActivateScene";
import { useActivityQuery } from "../queries/useActivityQuery";
import { useHouseholdContextQuery } from "../queries/useHouseholdContextQuery";
import { useNotificationsQuery } from "../queries/useNotificationsQuery";
import { countActiveLights, displayValue, roomCapability } from "../domain";
import type { AppData } from "../appTypes";
import Metric from "../components/Metric";
import SectionTitle from "../components/SectionTitle";
import RoomCard from "../components/RoomCard";
import ActivityFeed from "../components/ActivityFeed";
import HouseholdContextCard from "../components/HouseholdContextCard";
import MediaActivityCard from "../components/MediaActivityCard";
import { useTranslation } from "react-i18next";
export default function Dashboard({
  data,
  onNotifications,
}: {
  data: AppData;
  onNotifications: () => void;
}) {
  const { t, i18n } = useTranslation();
  const activateScene = useActivateScene();
  const { data: activity = [], isLoading: activityLoading } = useActivityQuery();
  const { data: context, isLoading: contextLoading } = useHouseholdContextQuery();
  const { data: notifications = [] } = useNotificationsQuery(true);
  const lounge = data.home.rooms.find((room) => room.name === "Lounge");
  const outside = data.home.rooms.find((room) => room.name === "Outside");
  const insideTemperature = lounge
    ? roomCapability(lounge, "temperature")
    : data.home.rooms
        .filter((room) => room.name !== "Outside")
        .map((room) => roomCapability(room, "temperature"))
        .find(Boolean);
  const outsideTemperature = outside
    ? roomCapability(outside, "temperature")
    : undefined;
  const now = new Date();
  const locale = i18n.resolvedLanguage ?? "en-GB";
  const greeting = now.getHours() < 12
    ? "morning"
    : now.getHours() < 18
      ? "afternoon"
      : "evening";
  const allCapabilities = data.home.rooms.flatMap((room) =>
    room.devices.flatMap((device) => device.capabilities),
  );
  const airQuality = allCapabilities.find((capability) => capability.kind === "air_quality");
  const activeFans = data.home.rooms
    .flatMap((room) => room.devices)
    .filter((device) =>
      device.name.toLowerCase().includes("fan") &&
      device.capabilities.some((capability) => capability.kind === "switch" && capability.value === true),
    ).length;
  const locks = data.home.rooms
    .flatMap((room) => room.devices)
    .flatMap((device) => device.capabilities)
    .filter((capability) => capability.kind === "lock");
  const enabledAutomations = data.automations.filter(
    (automation) => automation.enabled,
  ).length;
  return (
    <>
      <header className="mb-5 flex items-center justify-between">
        <div>
          <p className="mb-2 text-[9px] font-bold uppercase tracking-[.8px] text-[var(--text-muted)]">
            {new Intl.DateTimeFormat(locale, {
              weekday: "long",
              day: "numeric",
              month: "long",
            }).format(now).toLocaleUpperCase(locale)}
          </p>
          <h1 className="mb-1 text-[26px] font-semibold tracking-[-.65px]">
            {t(`home.${greeting}`)} <span>{greeting === "evening" ? "🌙" : "☀️"}</span>
          </h1>
          <p className="m-0 text-xs text-[var(--text-muted)]">{t("home.subtitle")}</p>
        </div>
        <button
          className="relative grid size-9 shrink-0 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface)] text-[var(--text-muted)] shadow-sm"
          onClick={onNotifications}
          aria-label="Open notifications"
        >
          <Bell size={19} />
          <i className="absolute right-1 top-1 size-2 rounded-full border-2 border-[var(--surface)] bg-rose-500" />
        </button>
      </header>
      <section className="mb-5 grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm max-[1000px]:grid-cols-2">
        <Metric
          icon={<Thermometer />}
          label={t("home.inside")}
          value={displayValue(insideTemperature)}
        />
        <Metric
          icon={<Wind />}
          label={t("home.outside")}
          value={displayValue(outsideTemperature)}
        />
        <Metric icon={<Activity />} label={t("home.airQuality")} value={displayValue(airQuality)} />
        <Metric
          icon={<Check />}
          label={t("home.alerts")}
          value={String(notifications.filter((notification) => !notification.read).length)}
        />
      </section>
      <HouseholdContextCard context={context} loading={contextLoading} />
      <MediaActivityCard />
      <SectionTitle title={t("home.activity")} action={t("nav.automations")} actionTo="/automations" />
      <section className="overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
        <div className="flex items-center gap-3 border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--success)_8%,var(--surface))] px-4 py-3">
          <span className="grid size-8 shrink-0 place-items-center rounded-md bg-emerald-500/10 text-emerald-600"><Check className="size-4" /></span>
          <div className="flex min-w-0 flex-col">
            <b className="text-xs">{t("home.normal")}</b>
            <small className="mt-0.5 text-[10px] text-[var(--text-muted)]">
              {t("home.watching", { count: enabledAutomations })}
            </small>
          </div>
        </div>
        <ActivityFeed entries={activity} loading={activityLoading} />
      </section>
      <SectionTitle
        title={t("home.routines")}
        action="View all"
        actionTo="/scenes"
      />
      <div className="grid grid-cols-4 gap-2 max-[1000px]:grid-cols-2">
        {data.scenes.map((s, i) => (
          <button className="grid min-h-14.5 grid-cols-[32px_1fr] items-center gap-x-2 gap-y-0.5 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3 text-left shadow-sm transition-colors hover:bg-[var(--surface-hover)] disabled:opacity-50" key={s.id} disabled={activateScene.isPending} onClick={() => activateScene.mutate(s.id)}>
            <span className={`row-span-2 grid size-8 place-items-center rounded-md ${i === 0 ? "bg-amber-500/10 text-amber-500" : i === 1 ? "bg-violet-500/10 text-violet-500" : "bg-[var(--accent-soft)] text-[var(--accent)]"}`}>
              <Film className="size-4" />
            </span>
            <b className="text-[11px]">{s.name}</b>
            <small className="text-[8px] text-[var(--text-muted)]">
              {s.actions.length ? `${s.actions.length} devices` : "Ready"}
            </small>
          </button>
        ))}
      </div>
      <SectionTitle title={t("home.roomContext")} action={t("home.allRooms")} actionTo="/rooms" />
      <div className="grid grid-cols-5 gap-2 max-[1000px]:grid-cols-3 max-[450px]:grid-cols-2">
        {data.home.rooms
          .filter((r) => r.name !== "Outside")
          .map((r, i) => (
            <RoomCard key={r.id} room={r} index={i} />
          ))}
      </div>
      <SectionTitle title={t("home.atGlance")} />
      <div className="grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] shadow-sm max-[1000px]:grid-cols-2">
        <Metric
          icon={<Lightbulb />}
          label="Lights"
          value={`${countActiveLights(data.home)} on`}
        />
        <Metric
          icon={<Lock />}
          label="Security"
          value={locks.length ? (locks.every((lock) => lock.value === true) ? "All secure" : "Unlocked") : "—"}
        />
        <Metric
          icon={<Users />}
          label="Presence"
          value={context?.mode === "away" ? "Away" : `${context?.occupied_rooms.length ?? 0} rooms`}
        />
        <Metric icon={<AirVent />} label="Fans" value={`${activeFans} on`} />
      </div>
    </>
  );
}
