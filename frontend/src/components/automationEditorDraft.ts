import type {
  Automation,
  AutomationAction,
  AutomationCondition,
  AutomationExecutionMode,
  AutomationInput,
  AutomationTrigger,
  CameraDetectionKind,
  CameraEventKind,
  MediaPlaybackState,
  MediaSession,
  Room,
  Scene,
} from "../types";
import {
  initialControlValue,
  type AutomationActionDraft,
  type AutomationSensor,
  type HouseholdMode,
} from "./automationEditorModel";

export type ConditionType = AutomationCondition["type"] | "none";
export type ConditionOperator = AutomationActionDraft["conditionOperator"];

export type SpeechDevice = {
  id: string;
  name: string;
  roomName: string;
};

export type AutomationEditorDraft = {
  name: string;
  triggerType: AutomationTrigger["type"];
  triggerCapability: string;
  threshold: number;
  eventValue: string;
  time: string;
  triggerMode: HouseholdMode;
  triggerCamera: string;
  cameraEventKind: CameraEventKind;
  cameraDetection: CameraDetectionKind | "any";
  mediaDevice: string;
  mediaState: MediaPlaybackState;
  days: string[];
  conditionType: ConditionType;
  conditionCapability: string;
  conditionLeftCapability: string;
  conditionRightCapability: string;
  conditionMargin: number;
  conditionValue: number;
  conditionOperator: ConditionOperator;
  conditionRoom: string;
  conditionOccupied: boolean;
  conditionMode: HouseholdMode;
  conditionStart: string;
  conditionEnd: string;
  sunOffset: number;
  forSeconds: number;
  hysteresis: number;
  executionMode: AutomationExecutionMode;
  maxRuntimeSeconds: number;
  retryAttempts: number;
  retryDelaySeconds: number;
  actions: AutomationActionDraft[];
};

type DraftContext = {
  automation?: Automation;
  numericSensors: AutomationSensor[];
  controls: AutomationSensor[];
  rooms: Room[];
  scenes: Scene[];
  mediaSessions: MediaSession[];
  speechDevices: SpeechDevice[];
  defaultLanguage: string;
};

export function createAutomationActionDraft(
  context: Omit<DraftContext, "automation" | "rooms">,
  draftId = Date.now(),
): AutomationActionDraft {
  return {
    draftId,
    type: "set_capability",
    capabilityId: context.controls[0]?.capability.id ?? "",
    message: "Haven took care of it.",
    notificationTitle: "",
    notificationPriority: "automatic",
    sceneId: context.scenes[0]?.id ?? "",
    restoreKey: "media_lounge",
    mediaDevice: context.mediaSessions[0]?.device_name ?? "",
    mediaCommand: "pause",
    speechDeviceId: context.speechDevices[0]?.id ?? "",
    speechLanguage: context.defaultLanguage,
    speechSlow: false,
    seconds: 30,
    value: initialControlValue(context.controls[0]?.capability),
    conditionCapabilityId: context.numericSensors[0]?.capability.id ?? "",
    conditionOperator: "greater_than",
    conditionValue: 20,
    timeoutSeconds: 300,
    thenSceneId: context.scenes[0]?.id ?? "",
    elseSceneId: "",
  };
}

function actionDrafts(context: DraftContext) {
  const drafts = context.automation?.actions.map<AutomationActionDraft>((action, draftId) => {
    const actionCondition =
      action.type === "wait_until" || action.type === "choose"
        ? action.condition
        : undefined;
    const comparison = actionCondition?.type === "comparison" ? actionCondition : undefined;
    const thenScene =
      action.type === "choose"
        ? action.then_actions.find((item) => item.type === "activate_scene")
        : undefined;
    const elseScene =
      action.type === "choose"
        ? action.else_actions.find((item) => item.type === "activate_scene")
        : undefined;
    return {
      draftId,
      type: action.type,
      capabilityId: action.type === "set_capability" ? action.capability_id : "",
      message:
        action.type === "create_notification" || action.type === "log_event"
          ? action.message
          : "",
      notificationTitle: action.type === "create_notification" ? action.title ?? "" : "",
      notificationPriority: action.type === "create_notification" ? action.priority ?? "automatic" : "automatic",
      sceneId:
        action.type === "activate_scene" || action.type === "activate_scene_with_restore"
          ? action.scene_id
          : "",
      restoreKey:
        action.type === "activate_scene_with_restore" || action.type === "restore_scene"
          ? action.restore_key
          : "media_lounge",
      mediaDevice: action.type === "control_media" ? action.device_name ?? "" : "",
      mediaCommand: action.type === "control_media" ? action.command : "pause",
      speechDeviceId: action.type === "speak_announcement" ? action.device_id : context.speechDevices[0]?.id ?? "",
      speechLanguage: action.type === "speak_announcement" ? action.language ?? context.defaultLanguage : context.defaultLanguage,
      speechSlow: action.type === "speak_announcement" ? action.slow : false,
      seconds: action.type === "delay" ? action.seconds : 30,
      value: action.type === "set_capability" ? action.value : true,
      conditionCapabilityId: comparison?.capability_id ?? context.numericSensors[0]?.capability.id ?? "",
      conditionOperator: comparison?.operator ?? "greater_than",
      conditionValue: typeof comparison?.value === "number" ? comparison.value : 20,
      timeoutSeconds: action.type === "wait_until" ? action.timeout_seconds : 300,
      thenSceneId: thenScene?.scene_id ?? context.scenes[0]?.id ?? "",
      elseSceneId: elseScene?.scene_id ?? "",
    };
  });
  return drafts?.length ? drafts : [createAutomationActionDraft(context)];
}

export function createAutomationEditorDraft(context: DraftContext): AutomationEditorDraft {
  const existingTrigger = context.automation?.trigger;
  const existingCondition = context.automation?.conditions?.[0];
  const policy = context.automation?.policy;
  return {
    name: context.automation?.name ?? "Comfort automation",
    triggerType: existingTrigger?.type ?? "numeric_above",
    triggerCapability: existingTrigger && "capability_id" in existingTrigger
      ? existingTrigger.capability_id
      : context.numericSensors[0]?.capability.id ?? "",
    threshold: existingTrigger?.type === "numeric_above" || existingTrigger?.type === "numeric_below" ? existingTrigger.value : 24,
    eventValue: existingTrigger?.type === "event_received" ? existingTrigger.value ?? "" : "",
    time: existingTrigger?.type === "time" ? existingTrigger.time : "22:30",
    triggerMode: existingTrigger?.type === "household_mode_changed" ? existingTrigger.mode : "away",
    triggerCamera: existingTrigger?.type === "camera_event" ? existingTrigger.camera_id ?? "" : "",
    cameraEventKind: existingTrigger?.type === "camera_event" ? existingTrigger.kind ?? "smart_detection" : "smart_detection",
    cameraDetection: existingTrigger?.type === "camera_event" ? existingTrigger.detection ?? "any" : "person",
    mediaDevice: existingTrigger?.type === "media_playback" ? existingTrigger.device_name ?? "" : "",
    mediaState: existingTrigger?.type === "media_playback" ? existingTrigger.state : "playing",
    days: existingTrigger?.type === "time" ? existingTrigger.days : [],
    conditionType: existingCondition?.type ?? "none",
    conditionCapability: existingCondition?.type === "comparison" ? existingCondition.capability_id : context.numericSensors[0]?.capability.id ?? "",
    conditionLeftCapability: existingCondition?.type === "capability_comparison" ? existingCondition.left_capability_id : context.numericSensors[0]?.capability.id ?? "",
    conditionRightCapability: existingCondition?.type === "capability_comparison" ? existingCondition.right_capability_id : context.numericSensors[1]?.capability.id ?? context.numericSensors[0]?.capability.id ?? "",
    conditionMargin: existingCondition?.type === "capability_comparison" ? existingCondition.margin : 2,
    conditionValue: existingCondition?.type === "comparison" && typeof existingCondition.value === "number" ? existingCondition.value : 20,
    conditionOperator: existingCondition?.type === "comparison" || existingCondition?.type === "capability_comparison" ? existingCondition.operator : "greater_than",
    conditionRoom: existingCondition?.type === "room_occupancy" ? existingCondition.room_id : context.rooms[0]?.id ?? "",
    conditionOccupied: existingCondition?.type === "room_occupancy" ? existingCondition.occupied : true,
    conditionMode: existingCondition?.type === "household_mode" ? existingCondition.mode : "home",
    conditionStart: existingCondition?.type === "time_range" ? existingCondition.start : "18:00",
    conditionEnd: existingCondition?.type === "time_range" ? existingCondition.end : "23:59",
    sunOffset: existingCondition?.type === "sun_below_horizon" ? existingCondition.offset_minutes : 0,
    forSeconds: policy?.for_seconds ?? 0,
    hysteresis: policy?.hysteresis ?? 0,
    executionMode: policy?.execution_mode ?? "single",
    maxRuntimeSeconds: policy?.max_runtime_seconds ?? 300,
    retryAttempts: policy?.retry_attempts ?? 0,
    retryDelaySeconds: policy?.retry_delay_seconds ?? 5,
    actions: actionDrafts(context),
  };
}

function triggerFromDraft(draft: AutomationEditorDraft): AutomationTrigger {
  if (draft.triggerType === "time") return { type: "time", time: draft.time, days: draft.days };
  if (draft.triggerType === "household_mode_changed") return { type: "household_mode_changed", mode: draft.triggerMode };
  if (draft.triggerType === "camera_event") return { type: "camera_event", camera_id: draft.triggerCamera || null, kind: draft.cameraEventKind, detection: draft.cameraEventKind === "smart_detection" && draft.cameraDetection !== "any" ? draft.cameraDetection : null };
  if (draft.triggerType === "media_playback") return { type: "media_playback", device_name: draft.mediaDevice || null, state: draft.mediaState };
  if (draft.triggerType === "manual") return { type: "manual" };
  if (draft.triggerType === "event_received") return { type: "event_received", capability_id: draft.triggerCapability, value: draft.eventValue.trim() || null };
  if (draft.triggerType === "numeric_above" || draft.triggerType === "numeric_below") return { type: draft.triggerType, capability_id: draft.triggerCapability, value: draft.threshold };
  return { type: draft.triggerType, capability_id: draft.triggerCapability };
}

function conditionsFromDraft(draft: AutomationEditorDraft): AutomationCondition[] {
  if (draft.conditionType === "comparison") return [{ type: "comparison", capability_id: draft.conditionCapability, operator: draft.conditionOperator, value: draft.conditionValue }];
  if (draft.conditionType === "capability_comparison") return [{ type: "capability_comparison", left_capability_id: draft.conditionLeftCapability, operator: draft.conditionOperator, right_capability_id: draft.conditionRightCapability, margin: draft.conditionMargin }];
  if (draft.conditionType === "room_occupancy") return [{ type: "room_occupancy", room_id: draft.conditionRoom, occupied: draft.conditionOccupied }];
  if (draft.conditionType === "time_range") return [{ type: "time_range", start: draft.conditionStart, end: draft.conditionEnd }];
  if (draft.conditionType === "household_mode") return [{ type: "household_mode", mode: draft.conditionMode }];
  if (draft.conditionType === "sun_below_horizon") return [{ type: "sun_below_horizon", offset_minutes: draft.sunOffset }];
  return [];
}

function actionsFromDraft(draft: AutomationEditorDraft, controls: AutomationSensor[]) {
  return draft.actions.flatMap<AutomationAction>((action) => {
    if (action.type === "set_capability") {
      const control = controls.find(({ capability }) => capability.id === action.capabilityId);
      if (!control) return [];
      return [{ type: "set_capability", device_id: control.device.id, capability_id: control.capability.id, value: action.value }];
    }
    if (action.type === "activate_scene") return [{ type: "activate_scene", scene_id: action.sceneId }];
    if (action.type === "activate_scene_with_restore") return [{ type: "activate_scene_with_restore", scene_id: action.sceneId, restore_key: action.restoreKey }];
    if (action.type === "restore_scene") return [{ type: "restore_scene", restore_key: action.restoreKey }];
    if (action.type === "control_media") return [{ type: "control_media", device_name: action.mediaDevice || null, command: action.mediaCommand }];
    if (action.type === "speak_announcement") return [{ type: "speak_announcement", device_id: action.speechDeviceId, message: action.message, language: action.speechLanguage || null, slow: action.speechSlow }];
    if (action.type === "create_notification") return [{ type: "create_notification", title: action.notificationTitle.trim() || null, message: action.message, priority: action.notificationPriority === "automatic" ? null : action.notificationPriority }];
    if (action.type === "delay") return [{ type: "delay", seconds: action.seconds }];
    const condition: AutomationCondition = { type: "comparison", capability_id: action.conditionCapabilityId, operator: action.conditionOperator, value: action.conditionValue };
    if (action.type === "wait_until") return [{ type: "wait_until", condition, timeout_seconds: action.timeoutSeconds }];
    if (action.type === "choose") return [{ type: "choose", condition, then_actions: [{ type: "activate_scene", scene_id: action.thenSceneId }], else_actions: action.elseSceneId ? [{ type: "activate_scene", scene_id: action.elseSceneId }] : [] }];
    return [{ type: action.type, message: action.message }];
  });
}

export function automationInputFromDraft(
  draft: AutomationEditorDraft,
  automation: Automation | undefined,
  controls: AutomationSensor[],
): AutomationInput {
  return {
    name: draft.name,
    enabled: automation?.enabled ?? true,
    trigger: triggerFromDraft(draft),
    conditions: conditionsFromDraft(draft),
    actions: actionsFromDraft(draft, controls),
    cooldown_seconds: automation?.cooldown_seconds ?? 300,
    policy: {
      for_seconds: draft.forSeconds,
      hysteresis: draft.hysteresis,
      execution_mode: draft.executionMode,
      max_runtime_seconds: draft.maxRuntimeSeconds,
      retry_attempts: draft.retryAttempts,
      retry_delay_seconds: draft.retryDelaySeconds,
    },
  };
}
