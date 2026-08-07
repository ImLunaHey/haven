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
import { api } from "../api";
import { useQuery } from "@tanstack/react-query";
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
  const { t } = useTranslation();
  const { data: activity = [], isLoading: activityLoading } = useQuery({
    queryKey: ["activity"],
    queryFn: api.activity,
    refetchInterval: 15_000,
  });
  const { data: context, isLoading: contextLoading } = useQuery({
    queryKey: ["household-context"],
    queryFn: api.context,
  });
  const lounge = data.home.rooms.find((r) => r.name === "Lounge")!,
    outside = data.home.rooms.find((r) => r.name === "Outside")!;
  const enabledAutomations = data.automations.filter(
    (automation) => automation.enabled,
  ).length;
  return (
    <>
      <header>
        <div>
          <p className="eyebrow">FRIDAY, 7 AUGUST</p>
          <h1>
            {t("home.greeting")} <span>☀️</span>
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
          value={displayValue(roomCapability(lounge, "temperature"))}
        />
        <Metric
          icon={<Wind />}
          label={t("home.outside")}
          value={displayValue(roomCapability(outside, "temperature"))}
        />
        <Metric icon={<Activity />} label={t("home.airQuality")} value={t("home.excellent")} />
        <Metric icon={<Check />} label={t("home.alerts")} value={t("home.none")} />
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
          <button key={s.id} onClick={() => api.activateScene(s.id)}>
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
        <Metric icon={<Lock />} label="Security" value="All secure" />
        <Metric icon={<Users />} label="Presence" value="Home" />
        <Metric icon={<AirVent />} label="Fans" value="1 on" />
      </div>
    </>
  );
}
