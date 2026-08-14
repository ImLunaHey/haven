import type {
  ActivityEntry,
  Automation,
  AutomationInput,
  AutomationRun,
  CalendarEvent,
  CalendarEventInput,
  ClaimDeviceInput,
  ConversationResponse,
  Device,
  DiscoveredDevice,
  HouseholdContext,
  Notification,
  NotificationDestinations,
  NotificationPolicySettings,
  Scene,
  SceneInput,
  ScheduledRoutine,
  SunOverview,
  TodoInput,
  TodoItem,
  UpdateNotificationPolicyInput,
  UpsertNotificationDestinationInput,
  WeatherForecast,
} from "../types";
import { request, requestStatus } from "./request";

export const automationApi = {
  calendar: () => request<CalendarEvent[]>("/api/calendar"),
  createCalendarEvent: (input: CalendarEventInput) =>
    request<CalendarEvent>("/api/calendar", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateCalendarEvent: (id: string, input: CalendarEventInput) =>
    request<CalendarEvent>(`/api/calendar/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  deleteCalendarEvent: (id: string) =>
    requestStatus(`/api/calendar/${id}`, { method: "DELETE" }),
  todos: () => request<TodoItem[]>("/api/todos"),
  createTodo: (input: TodoInput) =>
    request<TodoItem>("/api/todos", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateTodo: (id: string, input: TodoInput) =>
    request<TodoItem>(`/api/todos/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  deleteTodo: (id: string) =>
    requestStatus(`/api/todos/${id}`, { method: "DELETE" }),
  conversation: (text: string) =>
    request<ConversationResponse>("/api/conversation", {
      method: "POST",
      body: JSON.stringify({ text }),
    }),
  weather: (hours = 48) =>
    request<WeatherForecast>(`/api/weather?hours=${hours}`),
  sun: () => request<SunOverview | null>("/api/sun"),
  scenes: () => request<Scene[]>("/api/scenes"),
  automations: () => request<Automation[]>("/api/automations"),
  schedules: () => request<ScheduledRoutine[]>("/api/schedules"),
  discoveredDevices: () =>
    request<DiscoveredDevice[]>("/api/integrations/discovered"),
  claimDiscoveredDevice: (input: ClaimDeviceInput) =>
    request<Device>("/api/integrations/discovered/claim", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  activateScene: (id: string) =>
    requestStatus(`/api/scenes/${id}/activate`, { method: "POST" }),
  createScene: (input: SceneInput) =>
    request<Scene>("/api/scenes", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateScene: (id: string, input: SceneInput) =>
    request<Scene>(`/api/scenes/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  deleteScene: (id: string) =>
    requestStatus(`/api/scenes/${id}`, { method: "DELETE" }),
  runAutomation: (id: string) =>
    requestStatus(`/api/automations/${id}/run`, { method: "POST" }),
  createAutomation: (input: AutomationInput) =>
    request<Automation>("/api/automations", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateAutomation: (id: string, input: AutomationInput) =>
    request<Automation>(`/api/automations/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  deleteAutomation: (id: string) =>
    requestStatus(`/api/automations/${id}`, { method: "DELETE" }),
  runs: (id: string) =>
    request<AutomationRun[]>(`/api/automations/${id}/runs`),
  notifications: () => request<Notification[]>("/api/notifications"),
  notificationPolicy: () =>
    request<NotificationPolicySettings>("/api/notifications/policy"),
  updateNotificationPolicy: (input: UpdateNotificationPolicyInput) =>
    request<NotificationPolicySettings>("/api/notifications/policy", {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  notificationDestinations: () =>
    request<NotificationDestinations>("/api/notifications/destinations"),
  upsertNotificationDestination: (
    id: string,
    input: UpsertNotificationDestinationInput,
  ) =>
    request<NotificationDestinations>(
      `/api/notifications/destinations/${encodeURIComponent(id)}`,
      {
        method: "PUT",
        body: JSON.stringify(input),
      },
    ),
  deleteNotificationDestination: (id: string) =>
    request<NotificationDestinations>(
      `/api/notifications/destinations/${encodeURIComponent(id)}`,
      { method: "DELETE" },
    ),
  testNotificationDestination: (id: string) =>
    requestStatus(
      `/api/notifications/destinations/${encodeURIComponent(id)}/test`,
      { method: "POST" },
    ),
  activity: () => request<ActivityEntry[]>("/api/activity"),
  context: () => request<HouseholdContext>("/api/context"),
  setMode: (mode: HouseholdContext["mode"], durationMinutes?: number) =>
    request<HouseholdContext>("/api/context/mode", {
      method: "POST",
      body: JSON.stringify({
        mode,
        duration_minutes: durationMinutes,
      }),
    }),
  readNotification: (id: string) =>
    requestStatus(`/api/notifications/${id}/read`, { method: "PUT" }),
};
