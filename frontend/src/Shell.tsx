import { lazy, Suspense, useState } from "react";
import { NavLink, Route, Routes, useLocation } from "react-router-dom";
import {
  BatteryCharging,
  CalendarDays,
  Bell,
  Check,
  ChevronRight,
  Cog,
  Cctv,
  CloudCog,
  History as HistoryIcon,
  Globe2,
  Home as HomeIcon,
  HousePlug,
  Network as NetworkIcon,
  Radio,
  Tv,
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
const ServicesPage = lazy(() => import("./pages/ServicesPage"));
const WorldPage = lazy(() => import("./pages/WorldPage"));
const AutomationsPage = lazy(() => import("./pages/AutomationsPage"));
const ScenesPage = lazy(() => import("./pages/ScenesPage"));
const EnergyPage = lazy(() => import("./pages/EnergyPage"));
const NetworkPage = lazy(() => import("./pages/NetworkPage"));
const CamerasPage = lazy(() => import("./pages/CamerasPage"));
const MediaPage = lazy(() => import("./pages/MediaPage"));
const HistoryPage = lazy(() => import("./pages/HistoryPage"));
const SettingsPage = lazy(() => import("./pages/SettingsPage"));
const PlannerPage = lazy(() => import("./pages/PlannerPage"));
const CertificationsPage = lazy(() => import("./pages/CertificationsPage"));
const NotFoundPage = lazy(() => import("./pages/NotFoundPage"));
const nav = [
  [HomeIcon, "home", "/"],
  [HousePlug, "rooms", "/rooms"],
  [Radio, "devices", "/devices"],
  [CloudCog, "services", "/services"],
  [Globe2, "world", "/world"],
  [Workflow, "automations", "/automations"],
  [BatteryCharging, "energy", "/energy"],
  [NetworkIcon, "network", "/network"],
  [Cctv, "cameras", "/cameras"],
  [Tv, "media", "/media"],
  [HistoryIcon, "history", "/history"],
  [CalendarDays, "planner", "/planner"],
  [Cog, "settings", "/settings"],
] as const;
const mobileNavLabels = new Set(["home", "rooms", "services", "world", "automations", "energy", "network", "cameras", "media", "settings"]);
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
    return <div className="loading [height:70vh] [display:grid] [place-content:center] [grid-auto-flow:column] [gap:6px] [&_span]:[width:8px] [&_span]:[height:8px] [&_span]:[border-radius:50%] [&_span]:[background:#3478f6] [&_span]:animate-bounce [&_span:nth-child(2)]:[animation-delay:0.2s] [&_span:nth-child(3)]:[animation-delay:0.4s] fixed inset-0 grid place-items-center" aria-label="Loading Haven"><span /><span /><span /></div>;
  }
  if (auth.isError) {
    return (
      <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mx-auto grid min-h-screen max-w-sm place-content-center px-5 text-center">
        <Radio />
        <h2>Haven is unavailable</h2>
        <p>The local service could not be reached. Haven will reconnect automatically.</p>
        <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600]" onClick={() => void auth.refetch()}>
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
    <div className="grid min-h-screen max-w-full grid-cols-[216px_minmax(0,1fr)] overflow-x-clip max-[720px]:block">
      <aside className="fixed inset-y-0 left-0 z-10 flex w-[216px] flex-col border-r border-[var(--separator)] bg-[var(--sidebar)] px-3 pb-3.5 max-[720px]:hidden">
        <div className="-mx-3 mb-2.5 flex min-h-17 items-center gap-2.5 border-b border-[var(--separator)] px-4.5 text-sm font-bold">
          <span className="grid size-7.5 place-items-center rounded-[7px] bg-[var(--accent)] text-white">
            <HomeIcon size={18} />
          </span>
          <div className="flex min-w-0 flex-col leading-tight">
            <b className="text-[13px]">Haven</b>
            <small className="mt-0.5 text-[8px] font-semibold uppercase tracking-[.65px] text-[var(--text-muted)]">Home control</small>
          </div>
        </div>
        <nav className="grid gap-0.5" aria-label="Desktop navigation">
          {nav.map(([Icon, label, to]) => (
            <NavLink
              key={label}
              to={to}
              end={to === "/"}
              className={({ isActive }) =>
                `flex min-h-9.5 items-center !gap-2.5 !rounded-md !px-2.5 !py-2 !text-xs font-medium no-underline transition-colors ${
                  isActive
                    ? "bg-[var(--accent-soft)] text-[var(--accent)]"
                    : "text-[var(--text-muted)] hover:bg-[var(--surface-hover)] hover:text-[var(--text)]"
                }`
              }
            >
              <Icon className="size-4" />
              <span>{t(`nav.${label}`)}</span>
            </NavLink>
          ))}
        </nav>
        <div className="mt-auto flex items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-2">
          <div className="grid size-7.5 shrink-0 place-items-center rounded-md bg-[#20242a] text-[10px] text-white">{initials}</div>
          <span className="flex min-w-0 flex-1 flex-col">
            <b className="truncate text-[11px]">{currentUser?.name ?? data?.home.name ?? "Haven"}</b>
            <small className="truncate text-[9px] capitalize text-[var(--text-muted)]">{currentUser ? `Home ${currentUser.role}` : "Local home"}</small>
          </span>
          <ChevronRight className="size-4 text-[var(--text-muted)]" />
        </div>
      </aside>
      <main className="col-start-2 w-full max-w-[1600px] px-[clamp(24px,3.2vw,48px)] pb-14 pt-7.5 max-[720px]:px-2.5 max-[720px]:pb-[calc(74px+env(safe-area-inset-bottom))] max-[720px]:pt-0">
        <div className="sticky top-0 z-20 -mx-2.5 mb-2.5 hidden h-12 items-center justify-between border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--canvas)_90%,transparent)] px-3.5 backdrop-blur-lg max-[720px]:flex">
          <span className="grid size-6 place-items-center rounded-md bg-[var(--accent)] text-white">
            <HomeIcon className="size-3.5" />
          </span>
          <b className="text-xs font-semibold">{mobileTitle}</b>
          <span className={`size-2 rounded-full ${connected ? "bg-emerald-500" : "bg-amber-500"}`} />
        </div>
        {notice && (
          <div className="fixed right-6 top-5 z-30 flex w-[min(350px,calc(100vw-32px))] items-center gap-3 rounded-lg border border-[#34383f] bg-[#1a1c20f2] px-4 py-3 text-white shadow-xl backdrop-blur-xl max-[720px]:right-4">
            <Bell className="size-5 text-[#69a0ff]" />
            <span className="flex flex-col text-xs">
              <b className="mb-0.5 text-[10px] text-[#a9b9d1]">Haven</b>
              {notice}
            </span>
          </div>
        )}
        {error && !data ? (
          <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)]">
            <Radio />
            <h2>Finding your home</h2>
            <p>{error}</p>
            <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600]" onClick={load}>
              Try again
            </button>
          </div>
        ) : data ? (
          <MainContentErrorBoundary key={location.pathname}>
            <Suspense fallback={<div className="loading [height:70vh] [display:grid] [place-content:center] [grid-auto-flow:column] [gap:6px] [&_span]:[width:8px] [&_span]:[height:8px] [&_span]:[border-radius:50%] [&_span]:[background:#3478f6] [&_span]:animate-bounce [&_span:nth-child(2)]:[animation-delay:0.2s] [&_span:nth-child(3)]:[animation-delay:0.4s]" aria-label="Loading page"><span /><span /><span /></div>}>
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
              element={<Devices data={data} />}
            />
            <Route path="/services" element={<ServicesPage data={data} />} />
            <Route path="/world" element={<WorldPage />} />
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
            <Route path="/cameras" element={<CamerasPage />} />
            <Route path="/media" element={<MediaPage />} />
            <Route
              path="/history"
              element={<HistoryPage home={data.home} />}
            />
            <Route path="/planner" element={<PlannerPage />} />
            <Route path="/certifications" element={<CertificationsPage data={data} />} />
            <Route
              path="/settings"
              element={<SettingsPage connected={connected} data={data} />}
            />
            <Route path="*" element={<NotFoundPage />} />
              </Routes>
            </Suspense>
          </MainContentErrorBoundary>
        ) : (
          <div className="loading [height:70vh] [display:grid] [place-content:center] [grid-auto-flow:column] [gap:6px] [&_span]:[width:8px] [&_span]:[height:8px] [&_span]:[border-radius:50%] [&_span]:[background:#3478f6] [&_span]:animate-bounce [&_span:nth-child(2)]:[animation-delay:0.2s] [&_span:nth-child(3)]:[animation-delay:0.4s]">
            <span />
            <span />
            <span />
          </div>
        )}
        <nav className="fixed inset-x-0 bottom-0 z-30 !hidden grid-cols-10 border-t border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] px-1.5 pb-[calc(5px+env(safe-area-inset-bottom))] pt-1.5 shadow-[0_-1px_2px_#1118270a] backdrop-blur-lg max-[720px]:!grid" aria-label="Primary navigation">
          {nav
            .filter(([, label]) =>
              mobileNavLabels.has(label),
            )
            .map(([Icon, label, to]) => (
            <NavLink
              key={label}
              to={to}
              end={to === "/"}
              className={({ isActive }) =>
                `flex !min-h-11 min-w-0 flex-col items-center justify-center !gap-0.5 !rounded-md !px-0.5 !py-1 !text-[8px] no-underline ${isActive ? "bg-[var(--accent-soft)] text-[var(--accent)]" : "text-[var(--text-muted)]"}`
              }
            >
              <Icon className="size-4.5" />
              <span>{t(`nav.${label}`)}</span>
            </NavLink>
          ))}
        </nav>
      </main>
      {notificationOpen && (
        <>
          <button
            className="fixed inset-0 z-[39] border-0 bg-[#10182736] backdrop-blur-[2px]"
            aria-label="Close notifications"
            onClick={() => setNotificationOpen(false)}
          />
          <aside className="fixed inset-y-0 right-0 z-40 w-[min(420px,100vw)] border-l border-[var(--separator)] bg-[var(--canvas)] p-6 shadow-[-12px_0_32px_#1118271a]">
            <div className="flex items-center justify-between px-0.5 pb-5 pt-1">
              <div>
                <h2 className="m-0 text-2xl">Notifications</h2>
                <p className="mb-0 mt-1 text-xs text-[var(--text-muted)]">Recent moments from your home</p>
              </div>
              <button aria-label="Close notifications" className="grid size-9 place-items-center rounded-md border-0 bg-[var(--surface-muted)] text-[var(--text-muted)]" onClick={() => setNotificationOpen(false)}>
                <X className="size-4.5" />
              </button>
            </div>
            <div className="grid gap-2">
              {notifications.length ? (
                notifications.map((item) => (
                  <button
                    key={item.id}
                    className={`relative flex w-full items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-3.5 text-left ${item.read ? "opacity-65" : ""}`}
                    onClick={() => markRead(item)}
                  >
                    <span className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]">
                      <Bell className="size-4" />
                    </span>
                    <div className="flex min-w-0 flex-1 flex-col">
                      <span className="flex items-center gap-2"><b className="text-xs">{item.title}</b><small className="rounded bg-[var(--surface-muted)] px-1.5 py-0.5 text-[8px] capitalize text-[var(--text-muted)]">{item.priority}</small></span>
                      <span className="mt-1 text-[11px] text-[var(--text-muted)]">{item.message}</span>
                      <small className="mt-1 text-[10px] text-[var(--text-muted)]">
                        {new Date(item.created_at).toLocaleString([], {
                          dateStyle: "medium",
                          timeStyle: "short",
                        })}
                      </small>
                    </div>
                    {!item.read && <i className="size-1.5 shrink-0 rounded-full bg-[var(--accent)]" />}
                  </button>
                ))
              ) : (
                <div className="grid place-items-center px-5 py-20 text-center text-[var(--text-muted)]">
                  <Check className="mb-3 size-9 text-emerald-500" />
                  <b>All quiet</b>
                  <p className="mt-2 text-xs">There are no notifications yet.</p>
                </div>
              )}
            </div>
          </aside>
        </>
      )}
    </div>
  );
}
