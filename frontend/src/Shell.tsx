import { lazy, Suspense, useState } from "react";
import { Link, Navigate, NavLink, Route, Routes, useLocation } from "react-router-dom";
import {
  BatteryCharging,
  CalendarDays,
  Bell,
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
  ShieldCheck,
  Tv,
  UserRound,
  Workflow,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { useAuthStatusQuery } from "./queries/useAuthStatusQuery";
import useData from "./hooks/useData";
import LoginPage from "./pages/LoginPage";
import PasswordChangeRequiredPage from "./pages/PasswordChangeRequiredPage";
import MainContentErrorBoundary from "./components/MainContentErrorBoundary";
import NotificationDrawer from "./components/NotificationDrawer";
import LoadingDots from "./components/LoadingDots";
import ImpersonationBanner from "./components/ImpersonationBanner";
import { authClient } from "./authClient";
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
const ProfilePage = lazy(() => import("./pages/ProfilePage"));
const AdminPage = lazy(() => import("./pages/AdminPage"));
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
  [ShieldCheck, "admin", "/admin"],
] as const;
const mobileNavLabels = new Set(["home", "rooms", "services", "world", "automations", "energy", "network", "cameras", "media", "settings"]);
export default function Shell() {
  const { t } = useTranslation();
  const location = useLocation();
  const auth = useAuthStatusQuery();
  const clientSession = authClient.useSession();
  const accessGranted = auth.data?.authenticated === true;
  const rawSession = clientSession.data as { session?: { impersonatedBy?: string | null }; user?: { name?: string; mustChangePassword?: boolean } } | null;
  const passwordChangeRequired = rawSession?.user?.mustChangePassword === true;
  const { data, error, connected, notice, load } = useData(accessGranted && !passwordChangeRequired);
  const [notificationOpen, setNotificationOpen] = useState(false);
  const openNotifications = () => {
    setNotificationOpen(true);
  };
  const impersonatedBy = rawSession?.session?.impersonatedBy;
  const currentUser = auth.data?.user;
  const isOwner = currentUser?.role === "owner" && !impersonatedBy;
  const visibleNav = nav.filter(([, label]) => label !== "admin" || isOwner);
  const mobileKey =
    visibleNav.find(([, , to]) =>
      to === "/" ? location.pathname === "/" : location.pathname.startsWith(to),
    )?.[1];
  const mobileTitle = mobileKey
    ? t(`nav.${mobileKey}`)
    : "Haven";
  if (auth.isPending) {
    return <LoadingDots className="fixed inset-0" label="Loading Haven" />;
  }
  if (auth.isError) {
    return (
      <div className="mx-auto grid h-[70vh] min-h-screen max-w-sm place-content-center px-5 text-center text-[#8190a6] [&_svg]:mx-auto [&_svg]:size-[45px] [&_h2]:text-[#253047] [[data-theme=dark]_&_h2]:text-[var(--text)]">
        <Radio />
        <h2>Haven is unavailable</h2>
        <p>The local service could not be reached. Haven will reconnect automatically.</p>
        <button className="min-h-8.5 rounded-[var(--control-radius)] border border-[#0062db] bg-[var(--accent)] px-4.5 py-2.5 text-[11px] font-semibold text-white" onClick={() => void auth.refetch()}>
          Try again
        </button>
      </div>
    );
  }
  if (!accessGranted) {
    return <LoginPage />;
  }
  if (passwordChangeRequired) {
    return <PasswordChangeRequiredPage onChanged={() => void clientSession.refetch()} />;
  }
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
          {visibleNav.map(([Icon, label, to]) => (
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
        <NavLink aria-label="Open profile" className="mt-auto flex items-center gap-2 rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-2 text-[var(--text)] no-underline transition-colors hover:bg-[var(--surface-hover)]" to="/profile">
          <div className="grid size-7.5 shrink-0 place-items-center rounded-md bg-[#20242a] text-[10px] text-white">{initials}</div>
          <span className="flex min-w-0 flex-1 flex-col">
            <b className="truncate text-[11px]">{currentUser?.name ?? data?.home.name ?? "Haven"}</b>
            <small className="truncate text-[9px] capitalize text-[var(--text-muted)]">{currentUser ? `Home ${currentUser.role}` : "Local home"}</small>
          </span>
          <ChevronRight className="size-4 text-[var(--text-muted)]" />
        </NavLink>
      </aside>
      <main className="col-start-2 w-full max-w-[1600px] px-[clamp(24px,3.2vw,48px)] pb-14 pt-7.5 max-[720px]:px-2.5 max-[720px]:pb-[calc(74px+env(safe-area-inset-bottom))] max-[720px]:pt-0">
        <div className="sticky top-0 z-20 -mx-2.5 mb-2.5 hidden h-12 items-center justify-between border-b border-[var(--separator)] bg-[color-mix(in_srgb,var(--canvas)_90%,transparent)] px-3.5 backdrop-blur-lg max-[720px]:flex">
          <span className="grid size-6 place-items-center rounded-md bg-[var(--accent)] text-white">
            <HomeIcon className="size-3.5" />
          </span>
          <b className="text-xs font-semibold">{mobileTitle}</b>
          <Link aria-label="Open profile" className="relative grid size-7 place-items-center rounded-full bg-[var(--surface-muted)] text-[var(--text-muted)]" to="/profile"><UserRound className="size-3.5" /><span className={`absolute -right-0.5 -top-0.5 size-2 rounded-full ring-2 ring-[var(--canvas)] ${connected ? "bg-emerald-500" : "bg-amber-500"}`} /></Link>
        </div>
        {impersonatedBy && <ImpersonationBanner name={currentUser?.name ?? "this user"} />}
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
          <div className="flex h-[70vh] flex-col items-center justify-center text-center text-[#8190a6] [&_svg]:size-[45px] [&_h2]:text-[#253047] [[data-theme=dark]_&_h2]:text-[var(--text)]">
            <Radio />
            <h2>Finding your home</h2>
            <p>{error}</p>
            <button className="min-h-8.5 rounded-[var(--control-radius)] border border-[#0062db] bg-[var(--accent)] px-4.5 py-2.5 text-[11px] font-semibold text-white" onClick={load}>
              Try again
            </button>
          </div>
        ) : data ? (
          <MainContentErrorBoundary
            key={`${location.pathname}${location.search}${location.hash}`}
            showDetails={import.meta.env.DEV || isOwner}
          >
            <Suspense fallback={<LoadingDots label="Loading page" />}>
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
            <Route path="/profile" element={<ProfilePage />} />
            <Route path="/admin" element={isOwner ? <AdminPage /> : <Navigate replace to="/profile" />} />
            <Route path="*" element={<NotFoundPage />} />
              </Routes>
            </Suspense>
          </MainContentErrorBoundary>
        ) : (
          <LoadingDots label="Loading home" />
        )}
        <nav className="fixed inset-x-0 bottom-0 z-30 !hidden grid-cols-10 border-t border-[var(--separator)] bg-[color-mix(in_srgb,var(--surface)_94%,transparent)] px-1.5 pb-[calc(5px+env(safe-area-inset-bottom))] pt-1.5 shadow-[0_-1px_2px_#1118270a] backdrop-blur-lg max-[720px]:!grid" aria-label="Primary navigation">
          {visibleNav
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
      <NotificationDrawer
        onClose={() => setNotificationOpen(false)}
        open={notificationOpen}
      />
    </div>
  );
}
