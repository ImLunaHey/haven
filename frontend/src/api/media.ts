import type {
  Automation,
  DlnaBrowseResult,
  DlnaPlaybackInput,
  DlnaPlaybackResult,
  DlnaServer,
  DlnaSortOrder,
  GoogleTtsInfo,
  MediaAutomationPresetInput,
  MediaAutomationReadiness,
  MediaCommand,
  MediaItem,
  MediaOverview,
  RadioFacets,
  RadioPlayback,
  RadioStation,
  RadioStationFilter,
  SonosAlarmInput,
  SonosAlarmSummary,
  SonosFavoritePlaybackInput,
  SonosFavoriteSummary,
  SonosGroupCommandInput,
  SonosGroupingInput,
  SonosOverview,
  SonosQueueAddInput,
  TtsSynthesis,
  TtsSynthesisInput,
} from "../types";
import { request, requestStatus } from "./request";

export const mediaApi = {
  media: () => request<MediaOverview>("/api/media"),
  mediaLibrary: () => request<MediaItem[]>("/api/media/library"),
  sonos: () => request<SonosOverview>("/api/media/sonos"),
  sonosFavorites: () =>
    request<SonosFavoriteSummary[]>("/api/media/sonos/favorites"),
  sonosQueue: (groupId: string, start = 0, count = 100) => {
    const params = new URLSearchParams({
      start: String(start),
      count: String(count),
    });
    return request<DlnaBrowseResult>(
      `/api/media/sonos/groups/${encodeURIComponent(groupId)}/queue?${params}`,
    );
  },
  commandSonosGroup: (groupId: string, input: SonosGroupCommandInput) =>
    requestStatus(
      `/api/media/sonos/groups/${encodeURIComponent(groupId)}/command`,
      {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(input),
      },
    ),
  groupSonosPlayer: (playerId: string, input: SonosGroupingInput) =>
    requestStatus(
      `/api/media/sonos/players/${encodeURIComponent(playerId)}/group`,
      {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(input),
      },
    ),
  playSonosFavorite: (
    favoriteId: string,
    input: SonosFavoritePlaybackInput,
  ) =>
    requestStatus(
      `/api/media/sonos/favorites/${encodeURIComponent(favoriteId)}/play`,
      {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(input),
      },
    ),
  addSonosQueueItem: (groupId: string, input: SonosQueueAddInput) =>
    requestStatus(
      `/api/media/sonos/groups/${encodeURIComponent(groupId)}/queue`,
      {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(input),
      },
    ),
  createSonosAlarm: (input: SonosAlarmInput) =>
    request<SonosAlarmSummary>("/api/media/sonos/alarms", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  updateSonosAlarm: (id: number, input: SonosAlarmInput) =>
    request<SonosAlarmSummary>(`/api/media/sonos/alarms/${id}`, {
      method: "PUT",
      body: JSON.stringify(input),
    }),
  deleteSonosAlarm: (id: number) =>
    requestStatus(`/api/media/sonos/alarms/${id}`, { method: "DELETE" }),
  setSonosAlarmEnabled: (id: number, enabled: boolean) =>
    request<SonosAlarmSummary>(`/api/media/sonos/alarms/${id}`, {
      method: "PATCH",
      body: JSON.stringify({ enabled }),
    }),
  dlnaServers: () => request<DlnaServer[]>("/api/media/dlna/servers"),
  dlnaBrowse: (
    serverId: string,
    objectId = "0",
    start = 0,
    count = 100,
    search = "",
    sort: DlnaSortOrder = "default",
  ) => {
    const params = new URLSearchParams({
      object_id: objectId,
      start: String(start),
      count: String(count),
    });
    if (search.trim()) params.set("search", search.trim());
    if (sort !== "default") params.set("sort", sort);
    return request<DlnaBrowseResult>(
      `/api/media/dlna/servers/${encodeURIComponent(serverId)}/browse?${params}`,
    );
  },
  playDlnaResource: (input: DlnaPlaybackInput) =>
    request<DlnaPlaybackResult>("/api/media/dlna/play", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  radioStations: (filter: RadioStationFilter = {}) => {
    const params = new URLSearchParams();
    Object.entries(filter).forEach(([key, value]) => {
      if (value !== undefined && value !== false && value !== "") {
        params.set(key, String(value));
      }
    });
    const query = params.toString();
    return request<RadioStation[]>(
      `/api/media/radio/stations${query ? `?${query}` : ""}`,
    );
  },
  radioFacets: () => request<RadioFacets>("/api/media/radio/facets"),
  radioPlayback: (stationId: string) =>
    request<RadioPlayback>(
      `/api/media/radio/stations/${encodeURIComponent(stationId)}/playback`,
      { method: "POST" },
    ),
  googleTts: () => request<GoogleTtsInfo>("/api/media/tts"),
  synthesizeSpeech: (input: TtsSynthesisInput) =>
    request<TtsSynthesis>("/api/media/tts", {
      method: "POST",
      body: JSON.stringify(input),
    }),
  mediaCommand: (sessionId: string, command: MediaCommand) =>
    requestStatus(`/api/media/sessions/${sessionId}/command`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(command),
    }),
  mediaAutomationReadiness: () =>
    request<MediaAutomationReadiness>("/api/automations/presets/media/readiness"),
  createMediaAutomationPreset: (input: MediaAutomationPresetInput) =>
    request<Automation[]>("/api/automations/presets/media", {
      method: "POST",
      body: JSON.stringify(input),
    }),
};
