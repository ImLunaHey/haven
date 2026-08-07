import { useCallback, useEffect, useState } from "react";
import {
  BrowserRouter,
  Link,
  NavLink,
  Route,
  Routes,
  useParams,
} from "react-router-dom";
import {
  Activity,
  AirVent,
  ArrowLeft,
  Workflow,
  BarChart3,
  BatteryCharging,
  Bell,
  Check,
  ChevronRight,
  Cog,
  Film,
  History as HistoryIcon,
  Home as HomeIcon,
  HousePlug,
  Lightbulb,
  Lock,
  Menu,
  Plus,
  Power,
  Radio,
  Thermometer,
  Trash2,
  Users,
  Wind,
  X,
} from "lucide-react";
import { Area, AreaChart, ResponsiveContainer, Tooltip } from "recharts";
import {
  QueryClient,
  QueryClientProvider,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";
import { api } from "./api";
import type {
  Automation as AutomationType,
  AutomationInput,
  AutomationRun,
  Capability,
  Device,
  Health,
  HistoryPoint,
  Home,
  Notification as HomeNotification,
  RealtimeEvent,
  Room,
  Scene,
} from "./types";
import "./index.css";

type Data = { home: Home; scenes: Scene[]; automations: AutomationType[] };
const nav = [
  [HomeIcon, "Home", "/"],
  [HousePlug, "Rooms", "/rooms"],
  [Radio, "Devices", "/devices"],
  [Workflow, "Automations", "/automations"],
  [Film, "Scenes", "/scenes"],
  [BatteryCharging, "Energy", "/energy"],
  [HistoryIcon, "History", "/history"],
  [Cog, "Settings", "/settings"],
] as const;
function cap(d: Device, k: string) {
  return d.capabilities.find((c) => c.kind === k);
}
function roomCap(r: Room, k: string) {
  return r.devices.flatMap((d) => d.capabilities).find((c) => c.kind === k);
}
function numeric(c?: Capability) {
  return typeof c?.value === "number" ? c.value : 0;
}
function display(c?: Capability) {
  if (!c) return "—";
  return `${typeof c.value === "number" ? c.value.toFixed(1) : c.value}${c.unit ?? ""}`;
}
function useData() {
  const queryClient = useQueryClient();
  const { data, isError, refetch } = useQuery({
    queryKey: ["home-shell"],
    queryFn: async (): Promise<Data> => {
      const [home, scenes, automations] = await Promise.all([
        api.home(),
        api.scenes(),
        api.automations(),
      ]);
      return { home, scenes, automations };
    },
    staleTime: 30_000,
    retry: 3,
  });
  const [connected, setConnected] = useState(false);
  const [notice, setNotice] = useState("");
  const load = useCallback(async () => {
    await refetch();
  }, [refetch]);
  useEffect(() => {
    const ws = new WebSocket(
      `${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/api/realtime`,
    );
    ws.onopen = () => setConnected(true);
    ws.onclose = () => setConnected(false);
    ws.onmessage = (m) => {
      const e = JSON.parse(m.data) as RealtimeEvent;
      if (e.type === "state_changed" && "event" in e) {
        const event = e.event;
        queryClient.setQueryData<Data>(["home-shell"], (old) =>
          old
            ? {
                ...old,
                home: {
                  ...old.home,
                  rooms: old.home.rooms.map((r) => ({
                    ...r,
                    devices: r.devices.map((d) =>
                      d.id === event.device_id
                        ? {
                            ...d,
                            capabilities: d.capabilities.map((c) =>
                              c.id === event.capability_id
                                ? { ...c, value: event.value }
                                : c,
                            ),
                          }
                        : d,
                    ),
                  })),
                },
              }
            : old,
        );
      } else {
        if (
          e.type === "alert_created" &&
          "message" in e &&
          typeof e.message === "string"
        ) {
          setNotice(e.message);
          window.setTimeout(() => setNotice(""), 4500);
        }
        void queryClient.invalidateQueries({ queryKey: ["home-shell"] });
        if (e.type === "alert_created")
          void queryClient.invalidateQueries({ queryKey: ["notifications"] });
      }
    };
    return () => ws.close();
  }, [queryClient]);
  return {
    data,
    error: isError ? "Haven is reconnecting to your home…" : "",
    connected,
    notice,
    load,
  };
}
function Shell() {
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
              <span>{label}</span>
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
          <button onClick={() => setMenu(true)}>
            <Menu />
          </button>
          <b>Haven</b>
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
            <Route path="*" element={<ComingSoon />} />
          </Routes>
        ) : (
          <div className="loading">
            <span />
            <span />
            <span />
          </div>
        )}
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
function Dashboard({
  data,
  onNotifications,
}: {
  data: Data;
  onNotifications: () => void;
}) {
  const lounge = data.home.rooms.find((r) => r.name === "Lounge")!,
    outside = data.home.rooms.find((r) => r.name === "Outside")!;
  return (
    <>
      <header>
        <div>
          <p className="eyebrow">FRIDAY, 7 AUGUST</p>
          <h1>
            Good morning <span>☀️</span>
          </h1>
          <p>Everything looks good at home.</p>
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
          label="Inside"
          value={display(roomCap(lounge, "temperature"))}
        />
        <Metric
          icon={<Wind />}
          label="Outside"
          value={display(roomCap(outside, "temperature"))}
        />
        <Metric icon={<Activity />} label="Air quality" value="Excellent" />
        <Metric icon={<Check />} label="Alerts" value="None" />
      </section>
      <Title title="Favourite scenes" action="View all" actionTo="/scenes" />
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
      <Title title="Your home" action="All rooms" actionTo="/rooms" />
      <div className="room-grid">
        {data.home.rooms
          .filter((r) => r.name !== "Outside")
          .map((r, i) => (
            <RoomCard key={r.id} room={r} index={i} />
          ))}
      </div>
      <Title title="At a glance" />
      <div className="glance">
        <Metric
          icon={<Lightbulb />}
          label="Lights"
          value={`${countLights(data.home)} on`}
        />
        <Metric icon={<Lock />} label="Security" value="All secure" />
        <Metric icon={<Users />} label="Presence" value="Home" />
        <Metric icon={<AirVent />} label="Fans" value="1 on" />
      </div>
    </>
  );
}
function Metric({
  icon,
  label,
  value,
}: {
  icon: React.ReactNode;
  label: string;
  value: string;
}) {
  return (
    <div className="metric">
      <span>{icon}</span>
      <div>
        <b>{value}</b>
        <small>{label}</small>
      </div>
    </div>
  );
}
function Title({
  title,
  action,
  actionTo,
}: {
  title: string;
  action?: string;
  actionTo?: string;
}) {
  return (
    <div className="title">
      <h2>{title}</h2>
      {action && actionTo && (
        <Link to={actionTo}>
          {action}
          <ChevronRight size={15} />
        </Link>
      )}
    </div>
  );
}
function countLights(h: Home) {
  return h.rooms
    .flatMap((r) => r.devices)
    .filter((d) => d.name.includes("Light") && cap(d, "switch")?.value === true)
    .length;
}
function RoomCard({ room, index }: { room: Room; index: number }) {
  const occupied = roomCap(room, "occupancy")?.value === true;
  return (
    <NavLink to={`/rooms/${room.id}`} className="room-card">
      <div className={`room-image room-${index}`}>
        <span>{occupied ? "Occupied" : "Quiet"}</span>
      </div>
      <div className="room-body">
        <h3>
          {room.name}
          <ChevronRight />
        </h3>
        <div>
          <b>{display(roomCap(room, "temperature"))}</b>
          <span>·</span>
          <span>{display(roomCap(room, "humidity"))}</span>
        </div>
        <small>{room.devices.length} devices</small>
      </div>
    </NavLink>
  );
}
function Rooms({ rooms }: { rooms: Room[] }) {
  return (
    <Page title="Rooms" sub="Comfort and control, room by room">
      <div className="room-grid large">
        {rooms
          .filter((r) => r.name !== "Outside")
          .map((r, i) => (
            <RoomCard room={r} index={i} key={r.id} />
          ))}
      </div>
    </Page>
  );
}
function RoomDetail({ data }: { data: Data }) {
  const { id } = useParams();
  const room = data.home.rooms.find((r) => r.id === id);
  if (!room) return <ComingSoon />;
  const temp = roomCap(room, "temperature");
  const thermostat = room.devices.find((d) => cap(d, "target_temperature"));
  const target = thermostat && cap(thermostat, "target_temperature");
  const adjust = (delta: number) =>
    thermostat &&
    target &&
    api.command(
      thermostat.id,
      target.id,
      Math.round((numeric(target) + delta) * 2) / 2,
    );
  return (
    <>
      <div className="hero">
        <NavLink to="/rooms">
          <ArrowLeft />
        </NavLink>
        <div>
          <p>ROOM</p>
          <h1>{room.name}</h1>
          <span>
            {display(temp)} · {display(roomCap(room, "humidity"))}
          </span>
        </div>
      </div>
      <div className="detail-grid">
        <section className="panel climate">
          <Title title="Climate" />
          <div className="climate-now">
            <Thermometer />
            <strong>{display(temp)}</strong>
            <span>Comfortable</span>
          </div>
          {target && (
            <div className="target-control">
              <div>
                <small>Target temperature</small>
                <b>{display(target)}</b>
              </div>
              <button onClick={() => adjust(-0.5)}>−</button>
              <button onClick={() => adjust(0.5)}>+</button>
            </div>
          )}
          <MiniChart capability={temp} />
        </section>
        <section className="panel">
          <Title title="Devices" action="View all" actionTo="/devices" />
          <div className="device-list">
            {room.devices
              .filter((d) =>
                d.capabilities.some(
                  (c) => c.writable && c.kind !== "target_temperature",
                ),
              )
              .map((d) => (
                <DeviceRow key={d.id} device={d} />
              ))}
          </div>
        </section>
      </div>
    </>
  );
}
function DeviceRow({ device }: { device: Device }) {
  const control = device.capabilities.find(
    (c) => c.writable && ["switch", "fan", "brightness"].includes(c.kind),
  );
  const reading = device.capabilities[0];
  const on =
    control?.kind === "brightness"
      ? numeric(control) > 0
      : control?.value === true;
  const toggle = () =>
    control &&
    api.command(
      device.id,
      control.id,
      control.kind === "brightness" ? (on ? 0 : 70) : !on,
    );
  return (
    <div className="device">
      <span>
        <Lightbulb />
      </span>
      <div>
        <b>{device.name}</b>
        <small>
          {!device.available
            ? "Unavailable"
            : control
              ? on
                ? "On"
                : "Off"
              : display(reading)}
        </small>
      </div>
      {control && (
        <button
          className={on ? "on" : ""}
          onClick={toggle}
          aria-label={`${on ? "Turn off" : "Turn on"} ${device.name}`}
        >
          <Power />
        </button>
      )}
    </div>
  );
}
function MiniChart({
  capability,
  range = "24h",
  onData,
}: {
  capability?: Capability;
  range?: string;
  onData?: (points: HistoryPoint[]) => void;
}) {
  const { data: points = [] } = useQuery({
    queryKey: ["history", capability?.id, range],
    queryFn: () => api.history(capability!.id, range),
    enabled: Boolean(capability),
    staleTime: 3_000,
    refetchInterval: 8_000,
  });
  useEffect(() => {
    onData?.(points);
  }, [points, onData]);
  const data = points.slice(-180).map((p) => ({
    time: new Date(p.timestamp).toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
    }),
    value: p.value,
  }));
  return (
    <div className="chart">
      <ResponsiveContainer>
        <AreaChart data={data}>
          <defs>
            <linearGradient id="blue">
              <stop stopColor="#3478f6" stopOpacity=".28" />
              <stop offset="1" stopColor="#3478f6" stopOpacity="0" />
            </linearGradient>
          </defs>
          <Area
            type="monotone"
            dataKey="value"
            stroke="#3478f6"
            strokeWidth={2.4}
            fill="url(#blue)"
          />
          <Tooltip
            formatter={(value) => [
              `${Number(value).toFixed(1)}${capability?.unit ?? ""}`,
              capability?.name ?? "Value",
            ]}
            contentStyle={{ border: 0, borderRadius: 12 }}
          />
        </AreaChart>
      </ResponsiveContainer>
    </div>
  );
}
function Devices({ rooms }: { rooms: Room[] }) {
  return (
    <Page
      title="Devices"
      sub={`${rooms.flatMap((r) => r.devices).length} devices connected`}
    >
      <div className="panels">
        {rooms
          .filter((r) => r.name !== "Outside")
          .map((r) => (
            <section className="panel" key={r.id}>
              <Title title={r.name} />
              <div className="device-list">
                {r.devices.map((d) => (
                  <DeviceRow key={d.id} device={d} />
                ))}
              </div>
            </section>
          ))}
      </div>
    </Page>
  );
}
function AutomationsPage({
  data,
  reload,
}: {
  data: Data;
  reload: () => Promise<void>;
}) {
  const [editing, setEditing] = useState(false);
  const [expanded, setExpanded] = useState<string>();
  const [runs, setRuns] = useState<Record<string, AutomationRun[]>>({});
  const sensors = data.home.rooms.flatMap((r) =>
    r.devices.flatMap((d) =>
      d.capabilities
        .filter((c) => typeof c.value === "number")
        .map((c) => ({ room: r.name, device: d.name, cap: c })),
    ),
  );
  const controls = data.home.rooms.flatMap((r) =>
    r.devices.flatMap((d) =>
      d.capabilities
        .filter((c) => c.writable)
        .map((c) => ({ room: r.name, device: d, cap: c })),
    ),
  );
  const firstSensor = sensors[0],
    firstControl = controls[0];
  const [name, setName] = useState("Comfort automation");
  const [trigger, setTrigger] = useState(firstSensor?.cap.id ?? "");
  const [threshold, setThreshold] = useState(24);
  const [action, setAction] = useState(firstControl?.cap.id ?? "");
  const save = async () => {
    const target = controls.find((c) => c.cap.id === action);
    if (!target) return;
    const input: AutomationInput = {
      name,
      enabled: true,
      trigger_capability_id: trigger,
      above: threshold,
      action: {
        device_id: target.device.id,
        capability_id: target.cap.id,
        value: typeof target.cap.value === "boolean" ? true : 70,
      },
    };
    await api.createAutomation(input);
    setEditing(false);
    await reload();
  };
  const toggle = async (a: AutomationType) => {
    await api.updateAutomation(a.id, {
      name: a.name,
      enabled: !a.enabled,
      trigger_capability_id: a.trigger_capability_id,
      above: a.above,
      below: a.below,
      action: a.action,
    });
    await reload();
  };
  const remove = async (id: string) => {
    await api.deleteAutomation(id);
    await reload();
  };
  const showRuns = async (id: string) => {
    if (expanded === id) return setExpanded(undefined);
    setRuns((current) => ({ ...current, [id]: current[id] ?? [] }));
    setExpanded(id);
    const items = await api.runs(id);
    setRuns((current) => ({ ...current, [id]: items }));
  };
  return (
    <Page title="Automations" sub="Your home, quietly taking care of itself">
      <div className="page-actions">
        <button className="primary" onClick={() => setEditing((v) => !v)}>
          {editing ? <X /> : <Plus />}
          {editing ? "Cancel" : "New automation"}
        </button>
      </div>
      {editing && (
        <section className="panel rule-editor">
          <div className="rule-heading">
            <span>
              <Workflow />
            </span>
            <div>
              <h2>Create an automation</h2>
              <p>Build a rule using the language of your home.</p>
            </div>
          </div>
          <label>
            Name
            <input value={name} onChange={(e) => setName(e.target.value)} />
          </label>
          <div className="rule-line">
            <strong>WHEN</strong>
            <select
              value={trigger}
              onChange={(e) => setTrigger(e.target.value)}
            >
              {sensors.map((s) => (
                <option value={s.cap.id} key={s.cap.id}>
                  {s.room} {s.device.toLowerCase()}
                </option>
              ))}
            </select>
            <span>is above</span>
            <input
              type="number"
              value={threshold}
              onChange={(e) => setThreshold(Number(e.target.value))}
            />
            <span>°</span>
          </div>
          <div className="rule-line then">
            <strong>THEN</strong>
            <span>Set</span>
            <select value={action} onChange={(e) => setAction(e.target.value)}>
              {controls.map((c) => (
                <option value={c.cap.id} key={c.cap.id}>
                  {c.room} {c.device.name} · {c.cap.name}
                </option>
              ))}
            </select>
            <span>on</span>
          </div>
          <button className="primary save-rule" onClick={save}>
            Save automation
          </button>
        </section>
      )}
      <section className="panel automation-list">
        {data.automations.map((a) => (
          <div className="automation-block" key={a.id}>
            <div className="automation-row">
              <span>
                <Workflow />
              </span>
              <div>
                <b>{a.name}</b>
                <small>
                  {a.enabled ? "Active" : "Paused"} · WHEN a sensor changes →
                  THEN control a device
                </small>
              </div>
              <button onClick={() => api.runAutomation(a.id)}>Run</button>
              <button
                className="icon-action"
                onClick={() => showRuns(a.id)}
                aria-label={`Recent runs for ${a.name}`}
              >
                <HistoryIcon />
              </button>
              <button
                className="icon-action"
                onClick={() => remove(a.id)}
                aria-label={`Delete ${a.name}`}
              >
                <Trash2 />
              </button>
              <button
                className={a.enabled ? "switch on" : "switch"}
                onClick={() => toggle(a)}
                aria-label={`${a.enabled ? "Disable" : "Enable"} ${a.name}`}
              >
                <i />
              </button>
            </div>
            {expanded === a.id && (
              <div className="run-history">
                <strong>RECENT RUNS</strong>
                {runs[a.id]?.length ? (
                  runs[a.id].map((run) => (
                    <div className="run-row" key={run.id}>
                      <span className="run-success">
                        <Check />
                      </span>
                      <div>
                        <b>{run.status}</b>
                        <small>
                          {run.trigger.replaceAll("_", " ")} ·{" "}
                          {run.actions_executed} action
                        </small>
                      </div>
                      <time>
                        {new Date(run.finished_at).toLocaleTimeString([], {
                          hour: "2-digit",
                          minute: "2-digit",
                        })}
                      </time>
                    </div>
                  ))
                ) : (
                  <p>No runs recorded yet. Run this automation to test it.</p>
                )}
              </div>
            )}
          </div>
        ))}
      </section>
    </Page>
  );
}
function ScenesPage({ scenes }: { scenes: Scene[] }) {
  return (
    <Page title="Scenes" sub="Set the mood with one touch">
      <div className="scene-page">
        {scenes.map((s, i) => (
          <button key={s.id} onClick={() => api.activateScene(s.id)}>
            <span className={`scene-icon s${i}`}>
              <Film />
            </span>
            <div>
              <h2>{s.name}</h2>
              <p>{s.actions.length} coordinated actions</p>
            </div>
            <ChevronRight />
          </button>
        ))}
      </div>
    </Page>
  );
}
function EnergyPage({ rooms }: { rooms: Room[] }) {
  const capabilities = rooms.flatMap((r) =>
    r.devices.flatMap((d) => d.capabilities),
  );
  const power = capabilities.find((c) => c.kind === "power");
  const energy = capabilities.find((c) => c.kind === "energy");
  const [points, setPoints] = useState<HistoryPoint[]>([]);
  const capture = useCallback((items: HistoryPoint[]) => setPoints(items), []);
  const peak = points.length
    ? Math.max(...points.map((p) => p.value))
    : numeric(power);
  return (
    <Page title="Energy" sub="Understand your home without watching a meter">
      <div className="energy-metrics">
        <Metric
          icon={<BatteryCharging />}
          label="Live consumption"
          value={display(power)}
        />
        <Metric
          icon={<Activity />}
          label="Energy today"
          value={display(energy)}
        />
        <Metric
          icon={<BarChart3 />}
          label="Peak today"
          value={`${peak.toFixed(1)} kW`}
        />
      </div>
      <section className="panel energy-panel">
        <div className="energy-heading">
          <div>
            <small>LIVE CONSUMPTION</small>
            <h2>{display(power)}</h2>
            <p>Your usage is typical for this time of day.</p>
          </div>
          <span className="energy-status">
            <Check /> Normal
          </span>
        </div>
        <MiniChart capability={power} onData={capture} />
      </section>
    </Page>
  );
}
function HistoryPage({ rooms }: { rooms: Room[] }) {
  const lounge = rooms.find((r) => r.name === "Lounge")!;
  const t = roomCap(lounge, "temperature");
  const [range, setRange] = useState("24h");
  const [points, setPoints] = useState<HistoryPoint[]>([]);
  const capture = useCallback((items: HistoryPoint[]) => setPoints(items), []);
  const values = points.map((p) => p.value);
  const min = values.length ? Math.min(...values) : numeric(t);
  const max = values.length ? Math.max(...values) : numeric(t);
  const avg = values.length
    ? values.reduce((a, b) => a + b, 0) / values.length
    : numeric(t);
  return (
    <Page title="History" sub="A calm view of how your home changes">
      <section className="panel history-panel">
        <div className="history-head">
          <div>
            <small>LOUNGE TEMPERATURE</small>
            <h2>{display(t)}</h2>
            <p>Now · Comfortable</p>
          </div>
          <div className="ranges">
            {[
              ["24h", "24H"],
              ["7d", "7D"],
              ["30d", "30D"],
              ["12m", "12M"],
            ].map(([value, label]) => (
              <button
                key={value}
                className={range === value ? "active" : ""}
                onClick={() => setRange(value)}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
        <MiniChart capability={t} range={range} onData={capture} />
        <div className="history-stats">
          <div>
            <b>{avg.toFixed(1)}°</b>
            <small>Average</small>
          </div>
          <div>
            <b>{max.toFixed(1)}°</b>
            <small>Maximum</small>
          </div>
          <div>
            <b>{min.toFixed(1)}°</b>
            <small>Minimum</small>
          </div>
          <div>
            <b>{points.length}</b>
            <small>Readings</small>
          </div>
        </div>
      </section>
    </Page>
  );
}
function SettingsPage({ connected }: { connected: boolean }) {
  const { data: health } = useQuery({
    queryKey: ["health"],
    queryFn: () =>
      fetch("/api/health").then(
        (response) => response.json() as Promise<Health>,
      ),
    refetchInterval: 10_000,
  });
  const uptime = health
    ? `${Math.floor(health.uptime_seconds / 60)} minutes`
    : "Checking…";
  return (
    <Page title="Settings" sub="Haven is designed to stay quietly dependable">
      <div className="settings-grid">
        <section className="panel settings-section">
          <Title title="System" />
          <SettingRow
            label="Haven service"
            value={health?.status === "ok" ? "Operational" : "Checking…"}
            good={health?.status === "ok"}
          />
          <SettingRow
            label="Realtime connection"
            value={connected ? "Connected" : "Reconnecting"}
            good={connected}
          />
          <SettingRow label="Service uptime" value={uptime} />
          <SettingRow
            label="Database"
            value={health?.database ?? "Checking…"}
            good={health?.database === "connected"}
          />
        </section>
        <section className="panel settings-section">
          <Title title="Integrations" />
          {Object.entries(health?.integrations ?? {}).map(([name, status]) => (
            <SettingRow
              key={name}
              label={name === "mqtt" ? "MQTT" : "Simulation"}
              value={status.replaceAll("_", " ")}
              good={status === "connected"}
            />
          ))}
        </section>
        <section className="panel settings-section">
          <Title title="Network" />
          <SettingRow label="Frontend" value={location.host} />
          <SettingRow label="API routing" value="Same-origin proxy" good />
          <SettingRow label="Access" value="Local network & Tailscale" good />
        </section>
        <section className="panel settings-section">
          <Title title="Privacy" />
          <SettingRow label="Cloud dependency" value="None" good />
          <SettingRow label="Telemetry" value="Stored locally" good />
          <SettingRow label="Simulation mode" value="Enabled" good />
        </section>
      </div>
    </Page>
  );
}
function SettingRow({
  label,
  value,
  good,
}: {
  label: string;
  value: string;
  good?: boolean;
}) {
  return (
    <div className="setting-row">
      <div>
        <b>{label}</b>
        <small>{value}</small>
      </div>
      <span className={good ? "status-good" : "status-neutral"}>
        {good ? <Check /> : <Activity />}
      </span>
    </div>
  );
}
function Page({
  title,
  sub,
  children,
}: {
  title: string;
  sub: string;
  children: React.ReactNode;
}) {
  return (
    <>
      <header>
        <div>
          <h1>{title}</h1>
          <p>{sub}</p>
        </div>
      </header>
      {children}
    </>
  );
}
function ComingSoon() {
  return (
    <div className="empty">
      <Cog />
      <h2>Beautifully simple, coming next</h2>
      <p>This part of Haven is ready for its next integration.</p>
    </div>
  );
}
export default function App() {
  const [queryClient] = useState(
    () =>
      new QueryClient({
        defaultOptions: { queries: { refetchOnWindowFocus: false } },
      }),
  );
  return (
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <Shell />
      </BrowserRouter>
    </QueryClientProvider>
  );
}
