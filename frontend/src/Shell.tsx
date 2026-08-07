import { useState } from "react";
import { NavLink, Route, Routes, useLocation } from "react-router-dom";
import {
  BatteryCharging,
  Bell,
  Check,
  ChevronRight,
  Cog,
  Film,
  History as HistoryIcon,
  Home as HomeIcon,
  HousePlug,
  MoreHorizontal,
  Radio,
  Workflow,
  X,
} from "lucide-react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { api } from "./api";
import type { Notification as HomeNotification } from "./types";
import useData from "./hooks/useData";
import Dashboard from "./pages/Dashboard";
import Rooms from "./pages/Rooms";
import RoomDetail from "./pages/RoomDetail";
import Devices from "./pages/Devices";
import AutomationsPage from "./pages/AutomationsPage";
import ScenesPage from "./pages/ScenesPage";
import EnergyPage from "./pages/EnergyPage";
import HistoryPage from "./pages/HistoryPage";
import SettingsPage from "./pages/SettingsPage";
import NotFoundPage from "./pages/NotFoundPage";
const nav = [
  [HomeIcon, "home", "/"],
  [HousePlug, "rooms", "/rooms"],
  [Radio, "devices", "/devices"],
  [Workflow, "automations", "/automations"],
  [Film, "scenes", "/scenes"],
  [BatteryCharging, "energy", "/energy"],
  [HistoryIcon, "history", "/history"],
  [Cog, "settings", "/settings"],
] as const;
export default function Shell() {
  const { t } = useTranslation();
  const location = useLocation();
  const { data, error, connected, notice, load } = useData();
  const [menu, setMenu] = useState(false);
  const [notificationOpen, setNotificationOpen] = useState(false);
  const queryClient = useQueryClient();
  const { data: notifications = [] } = useQuery({
    queryKey: ["notifications"],
    queryFn: api.notifications,
    enabled: notificationOpen,
  });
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
    if (!item.read) await api.readNotification(item.id);
    queryClient.setQueryData<HomeNotification[]>(
      ["notifications"],
      (items = []) =>
        items.map((n) => (n.id === item.id ? { ...n, read: true } : n)),
    );
  };
  return (
    <div className="app">
      <aside className={menu ? "open" : ""}>
        <div className="brand">
          <span>
            <HomeIcon size={18} />
          </span>
          Haven
          <button onClick={() => setMenu(false)}>
            <X />
          </button>
        </div>
        <nav>
          {nav.map(([Icon, label, to]) => (
            <NavLink
              key={label}
              to={to}
              end={to === "/"}
              onClick={() => setMenu(false)}
            >
              <Icon size={18} />
              <span>{t(`nav.${label}`)}</span>
            </NavLink>
          ))}
        </nav>
        <div className="profile">
          <div>LW</div>
          <span>
            <b>Luna Williams</b>
            <small>Home owner</small>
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
          <Routes>
            <Route
              path="/"
              element={
                <Dashboard data={data} onNotifications={openNotifications} />
              }
            />
            <Route path="/rooms" element={<Rooms rooms={data.home.rooms} />} />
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
              element={<ScenesPage scenes={data.scenes} />}
            />
            <Route
              path="/energy"
              element={<EnergyPage rooms={data.home.rooms} />}
            />
            <Route
              path="/history"
              element={<HistoryPage rooms={data.home.rooms} />}
            />
            <Route
              path="/settings"
              element={<SettingsPage connected={connected} />}
            />
            <Route path="*" element={<NotFoundPage />} />
          </Routes>
        ) : (
          <div className="loading">
            <span />
            <span />
            <span />
          </div>
        )}
        <nav className="mobile-tabs" aria-label="Primary navigation">
          {nav.slice(0, 4).map(([Icon, label, to]) => (
            <NavLink key={label} to={to} end={to === "/"}>
              <Icon />
              <span>{t(`nav.${label}`)}</span>
            </NavLink>
          ))}
          <button onClick={() => setMenu(true)} aria-label="More navigation">
            <MoreHorizontal />
            <span>{t("nav.more")}</span>
          </button>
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
