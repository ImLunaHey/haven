import { Bell } from "lucide-react";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { AppData } from "../appTypes";
import ActivityFeed from "../components/ActivityFeed";
import HomeAutomationCard from "../components/HomeAutomationCard";
import HomeCameraCard from "../components/HomeCameraCard";
import HomeEnergyCard from "../components/HomeEnergyCard";
import HomePsnCard from "../components/HomePsnCard";
import HomeRoomList from "../components/HomeRoomList";
import HomeRoutineGrid from "../components/HomeRoutineGrid";
import HomeStatusCard from "../components/HomeStatusCard";
import MediaActivityCard from "../components/MediaActivityCard";
import SectionTitle from "../components/SectionTitle";
import WeatherPanel from "../components/WeatherPanel";
import { useActivityQuery } from "../queries/useActivityQuery";
import { useHouseholdContextQuery } from "../queries/useHouseholdContextQuery";
import { useNotificationsQuery } from "../queries/useNotificationsQuery";

function recentHomeActivity(entries: ReturnType<typeof useActivityQuery>["data"] = []) {
  const recentSystemCutoff = Date.now() - 60 * 60 * 1_000;
  return entries.filter((entry) =>
    entry.kind !== "system" || new Date(entry.created_at).getTime() >= recentSystemCutoff,
  );
}

export default function Dashboard({
  data,
  onNotifications,
}: {
  data: AppData;
  onNotifications: () => void;
}) {
  const { t, i18n } = useTranslation();
  const { data: activity = [], isLoading: activityLoading } = useActivityQuery();
  const { data: context, isLoading: contextLoading } = useHouseholdContextQuery();
  const { data: notifications = [] } = useNotificationsQuery(true);
  const now = new Date();
  const locale = i18n.resolvedLanguage ?? "en-GB";
  const dateFormatter = useMemo(() => new Intl.DateTimeFormat(locale, {
    weekday: "long",
    day: "numeric",
    month: "long",
  }), [locale]);
  const greeting = now.getHours() < 12
    ? "morning"
    : now.getHours() < 18
      ? "afternoon"
      : "evening";
  const unread = notifications.filter((notification) => !notification.read).length;
  const visibleActivity = recentHomeActivity(activity);

  return (
    <>
      <header className="mb-4 flex items-center justify-between sm:mb-5">
        <div>
          <p className="mb-1.5 text-[9px] font-bold uppercase tracking-[.1em] text-[var(--text-muted)]">
            {dateFormatter.format(now).toLocaleUpperCase(locale)}
          </p>
          <h1 className="mb-1 text-[26px] font-semibold tracking-[-.65px]">
            {t(`home.${greeting}`)}
          </h1>
          <p className="m-0 text-xs text-[var(--text-muted)]">{t("home.subtitle")}</p>
        </div>
        <button
          aria-label={unread > 0 ? `Open notifications, ${unread} unread` : "Open notifications"}
          className="relative grid size-9 shrink-0 place-items-center rounded-md border border-[var(--separator)] bg-[var(--surface)] text-[var(--text-muted)] shadow-sm"
          onClick={onNotifications}
          type="button"
        >
          <Bell size={18} />
          {unread > 0 && <i className="absolute right-1 top-1 size-2 rounded-full border-2 border-[var(--surface)] bg-rose-500" />}
        </button>
      </header>

      <div className="mb-3 grid gap-3">
        <WeatherPanel hours={24} />
      </div>

      <div className="grid gap-3 lg:grid-cols-[minmax(0,1.65fr)_minmax(260px,.75fr)]">
        <HomeStatusCard context={context} home={data.home} loading={contextLoading} notifications={notifications} />
        <HomeAutomationCard activity={activity} automations={data.automations} />
      </div>

      <div className="mt-3 grid gap-3 lg:grid-cols-2">
        <HomeCameraCard />
        <HomeEnergyCard />
      </div>

      <HomePsnCard />

      <MediaActivityCard />

      <SectionTitle title={t("home.routinesShort")} action={t("home.seeAll")} actionTo="/scenes" />
      <HomeRoutineGrid scenes={data.scenes} />

      <SectionTitle title={t("home.aroundHome")} action={t("home.allRooms")} actionTo="/rooms" />
      <HomeRoomList context={context} rooms={data.home.rooms} />

      <SectionTitle title={t("home.recentlyHandled")} action={t("nav.automations")} actionTo="/automations" />
      <section className="overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
        <ActivityFeed entries={visibleActivity} limit={3} loading={activityLoading} />
      </section>
    </>
  );
}
