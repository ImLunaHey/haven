import { lazy, Suspense, useState } from "react";
import { NavLink, Route, Routes, useLocation } from "react-router-dom";
import {
  BatteryCharging,
  CalendarDays,
  Bell,
  Check,
  ChevronRight,
  Cog,
  Film,
  History as HistoryIcon,
  Home as HomeIcon,
  HousePlug,
  Network as NetworkIcon,
  Radio,
  Workflow,
  X,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import type { Notification as HomeNotification } from "./types";
import { useNotificationsQuery } from "./queries/useNotificationsQuery";
import { useMarkNotificationRead } from "./queries/useMarkNotificationRead";
import { useAuthStatusQuery } from "./queries/useAuthStatusQuery";
import useData from "./hooks/useData";
import LoginPage from "./pages/LoginPage";
import MainContentErrorBoundary from "./components/MainContentErrorBoundary";
const Dashboard = lazy(() => import("./pages/Dashboard"));
const Rooms = lazy(() => import("./pages/Rooms"));
const RoomDetail = lazy(() => import("./pages/RoomDetail"));
const Devices = lazy(() => import("./pages/Devices"));
const AutomationsPage = lazy(() => import("./pages/AutomationsPage"));
const ScenesPage = lazy(() => import("./pages/ScenesPage"));
const EnergyPage = lazy(() => import("./pages/EnergyPage"));
const NetworkPage = lazy(() => import("./pages/NetworkPage"));
const HistoryPage = lazy(() => import("./pages/HistoryPage"));
const SettingsPage = lazy(() => import("./pages/SettingsPage"));
const PlannerPage = lazy(() => import("./pages/PlannerPage"));
const NotFoundPage = lazy(() => import("./pages/NotFoundPage"));
const nav = [
  [HomeIcon, "home", "/"],
  [HousePlug, "rooms", "/rooms"],
  [Radio, "devices", "/devices"],
  [Workflow, "automations", "/automations"],
  [Film, "scenes", "/scenes"],
  [BatteryCharging, "energy", "/energy"],
  [NetworkIcon, "network", "/network"],
  [HistoryIcon, "history", "/history"],
  [CalendarDays, "planner", "/planner"],
  [Cog, "settings", "/settings"],
] as const;
export default function Shell() {
  const { t } = useTranslation();
  const location = useLocation();
  const auth = useAuthStatusQuery();
  const accessGranted = auth.data?.authenticated === true;
  const { data, error, connected, notice, load } = useData(accessGranted);
  const [notificationOpen, setNotificationOpen] = useState(false);
  const { data: notifications = [] } = useNotificationsQuery(notificationOpen);
  const markReadMutation = useMarkNotificationRead();
  const openNotifications = () => {
    setNotificationOpen(true);
  };
  const mobileKey =
    nav.find(([, , to]) =>
      to === "/" ? location.pathname === "/" : location.pathname.startsWith(to),
    )?.[1];
  const mobileTitle = mobileKey
    ? t(`nav.${mobileKey}`)
    : "Haven";
  const markRead = async (item: HomeNotification) => {
    await markReadMutation.mutateAsync(item);
  };
  if (auth.isPending) {
    return <div className="loading app-loading"><span /><span /><span /></div>;
  }
  if (auth.isError) {
    return (
      <div className="empty auth-unavailable">
        <Radio />
        <h2>Haven is unavailable</h2>
        <p>The local service could not be reached.</p>
        <button className="primary" onClick={() => void auth.refetch()}>
          Try again
        </button>
      </div>
    );
  }
  if (!accessGranted) {
    return <LoginPage />;
  }
  const currentUser = auth.data.user;
  const initials = currentUser?.name
    .split(/\s+/)
    .map((part) => part[0])
    .join("")
    .slice(0, 2)
    .toUpperCase() || "H";
  return (
    <div className="app">
      <aside className="sidebar">
        <div className="brand">
          <span>
            <HomeIcon size={18} />
          </span>
          <div className="brand-copy">
            <b>Haven</b>
            <small>Home control</small>
          </div>
        </div>
        <nav aria-label="Desktop navigation">
          {nav.map(([Icon, label, to]) => (
            <NavLink
              key={label}
              to={to}
              end={to === "/"}
            >
              <Icon size={18} />
              <span>{t(`nav.${label}`)}</span>
            </NavLink>
          ))}
        </nav>
        <div className="profile">
          <div>{initials}</div>
          <span>
            <b>{currentUser?.name ?? data?.home.name ?? "Haven"}</b>
            <small>{currentUser ? `Home ${currentUser.role}` : "Local home"}</small>
          </span>
          <ChevronRight size={16} />
        </div>
      </aside>
      <main>
        <div className="mobile-head">
          <span className="mobile-brand">
            <HomeIcon />
          </span>
          <b>{mobileTitle}</b>
          <span className={connected ? "live" : "offline"} />
        </div>
        {notice && (
          <div className="toast">
            <Bell />
            <span>
              <b>Haven</b>
              {notice}
            </span>
          </div>
        )}
        {error && !data ? (
          <div className="empty">
            <Radio />
            <h2>Finding your home</h2>
            <p>{error}</p>
            <button className="primary" onClick={load}>
              Try again
            </button>
          </div>
        ) : data ? (
          <MainContentErrorBoundary key={location.pathname}>
            <Suspense fallback={<div className="loading" aria-label="Loading page"><span /><span /><span /></div>}>
              <Routes>
            <Route
              path="/"
              element={
                <Dashboard data={data} onNotifications={openNotifications} />
              }
            />
            <Route path="/rooms" element={<Rooms home={data.home} />} />
            <Route path="/rooms/:id" element={<RoomDetail data={data} />} />
            <Route
              path="/devices"
              element={<Devices rooms={data.home.rooms} />}
            />
            <Route
              path="/automations"
              element={<AutomationsPage data={data} reload={load} />}
            />
            <Route
              path="/scenes"
              element={<ScenesPage data={data} />}
            />
            <Route
              path="/energy"
              element={<EnergyPage />}
            />
            <Route path="/network" element={<NetworkPage />} />
            <Route
              path="/history"
              element={<HistoryPage rooms={data.home.rooms} />}
            />
            <Route path="/planner" element={<PlannerPage />} />
            <Route
              path="/settings"
              element={<SettingsPage connected={connected} rooms={data.home.rooms} />}
            />
            <Route path="*" element={<NotFoundPage />} />
              </Routes>
            </Suspense>
          </MainContentErrorBoundary>
        ) : (
          <div className="loading">
            <span />
            <span />
            <span />
          </div>
        )}
        <nav className="mobile-tabs" aria-label="Primary navigation">
          {nav
            .filter(([, label]) =>
              ["home", "rooms", "automations", "energy", "network", "settings"].includes(label),
            )
            .map(([Icon, label, to]) => (
            <NavLink key={label} to={to} end={to === "/"}>
              <Icon />
              <span>{t(`nav.${label}`)}</span>
            </NavLink>
          ))}
        </nav>
      </main>
      {notificationOpen && (
        <>
          <button
            className="drawer-scrim"
            aria-label="Close notifications"
            onClick={() => setNotificationOpen(false)}
          />
          <aside className="notification-drawer">
            <div className="drawer-head">
              <div>
                <h2>Notifications</h2>
                <p>Recent moments from your home</p>
              </div>
              <button onClick={() => setNotificationOpen(false)}>
                <X />
              </button>
            </div>
            <div className="notification-list">
              {notifications.length ? (
                notifications.map((item) => (
                  <button
                    key={item.id}
                    className={
                      item.read ? "notification-item read" : "notification-item"
                    }
                    onClick={() => markRead(item)}
                  >
                    <span>
                      <Bell />
                    </span>
                    <div>
                      <b>{item.message}</b>
                      <small>
                        {new Date(item.created_at).toLocaleString([], {
                          dateStyle: "medium",
                          timeStyle: "short",
                        })}
                      </small>
                    </div>
                    {!item.read && <i />}
                  </button>
                ))
              ) : (
                <div className="drawer-empty">
                  <Check />
                  <b>All quiet</b>
                  <p>There are no notifications yet.</p>
                </div>
              )}
            </div>
          </aside>
        </>
      )}
    </div>
  );
}
