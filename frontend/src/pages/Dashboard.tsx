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
      <header>
        <div>
          <p className="eyebrow">
            {new Intl.DateTimeFormat(locale, {
              weekday: "long",
              day: "numeric",
              month: "long",
            }).format(now).toLocaleUpperCase(locale)}
          </p>
          <h1>
            {t(`home.${greeting}`)} <span>{greeting === "evening" ? "🌙" : "☀️"}</span>
          </h1>
          <p>{t("home.subtitle")}</p>
        </div>
        <button
          className="round"
          onClick={onNotifications}
          aria-label="Open notifications"
        >
          <Bell size={19} />
          <i />
        </button>
      </header>
      <section className="metrics">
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
      <SectionTitle title={t("home.activity")} action={t("nav.automations")} actionTo="/automations" />
      <section className="panel autonomy-panel">
        <div className="autonomy-status">
          <span><Check /></span>
          <div>
            <b>{t("home.normal")}</b>
            <small>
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
      <div className="scenes">
        {data.scenes.map((s, i) => (
          <button key={s.id} disabled={activateScene.isPending} onClick={() => activateScene.mutate(s.id)}>
            <span className={`scene-icon s${i}`}>
              <Film />
            </span>
            <b>{s.name}</b>
            <small>
              {s.actions.length ? `${s.actions.length} devices` : "Ready"}
            </small>
          </button>
        ))}
      </div>
      <SectionTitle title={t("home.roomContext")} action={t("home.allRooms")} actionTo="/rooms" />
      <div className="room-grid">
        {data.home.rooms
          .filter((r) => r.name !== "Outside")
          .map((r, i) => (
            <RoomCard key={r.id} room={r} index={i} />
          ))}
      </div>
      <SectionTitle title={t("home.atGlance")} />
      <div className="glance">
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
