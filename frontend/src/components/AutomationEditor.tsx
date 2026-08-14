import { useMemo, useState } from "react";
import { Workflow, X } from "lucide-react";
import type { AppData } from "../appTypes";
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
} from "../types";
import { useCreateAutomation } from "../queries/useCreateAutomation";
import { useUpdateAutomation } from "../queries/useUpdateAutomation";
import { useCamerasQuery } from "../queries/useCamerasQuery";
import { useMediaQuery } from "../queries/useMediaQuery";
import { useGoogleTtsQuery } from "../queries/useGoogleTtsQuery";
import AutomationActionsFields from "./AutomationActionsFields";
import AutomationConditionFields, {
  type ConditionOperator,
  type ConditionType,
} from "./AutomationConditionFields";
import AutomationReliabilityFields from "./AutomationReliabilityFields";
import AutomationTriggerFields from "./AutomationTriggerFields";
import {
  initialControlValue,
  type AutomationActionDraft,
  type HouseholdMode,
} from "./automationEditorModel";
import { deviceAllowsAutomaticControl } from "../domain";

// react-doctor-disable-next-line react-doctor/no-giant-component -- orchestration boundary; trigger, condition, reliability, and action UIs are already isolated components
export default function AutomationEditor({
  data,
  automation,
  onClose,
}: {
  data: AppData;
  automation?: Automation;
  onClose: () => void;
}) {
  const create = useCreateAutomation();
  const update = useUpdateAutomation();
  const cameras = useCamerasQuery();
  const media = useMediaQuery();
  const tts = useGoogleTtsQuery();
  const sensors = useMemo(
    () =>
      [...data.home.rooms.flatMap((room) =>
        room.devices.flatMap((device) =>
          device.capabilities.map((capability) => ({ locationName: room.name, device, capability })),
        ),
      ), ...data.home.services.flatMap((device) =>
        device.capabilities.map((capability) => ({ locationName: "Services", device, capability })),
      )],
    [data.home.rooms, data.home.services],
  );
  const numericSensors = sensors.filter(
    ({ capability }) => typeof capability.value === "number",
  );
  const booleanSensors = sensors.filter(
    ({ capability }) => typeof capability.value === "boolean",
  );
  const eventSensors = sensors.filter(({ capability }) =>
    capability.kind === "button_event" || capability.kind === "dimmer_event",
  );
  const controls = sensors.filter(({ device, capability }) =>
    deviceAllowsAutomaticControl(device) && capability.writable,
  );
  const speechDevices = data.home.rooms.flatMap((room) => room.devices
    .filter((device) =>
      device.available
      && deviceAllowsAutomaticControl(device)
      && device.capabilities.some((capability) => capability.writable && capability.kind === "media_source")
      && device.capabilities.some((capability) => capability.writable && capability.kind === "media_state"),
    )
    .map((device) => ({ id: device.id, name: device.name, roomName: room.name })));
  const existingTrigger = automation?.trigger;
  const [name, setName] = useState(automation?.name ?? "Comfort automation");
  const [triggerType, setTriggerType] = useState<AutomationTrigger["type"]>(
    existingTrigger?.type ?? "numeric_above",
  );
  const [triggerCapability, setTriggerCapability] = useState(
    existingTrigger && "capability_id" in existingTrigger
      ? existingTrigger.capability_id
      : numericSensors[0]?.capability.id ?? "",
  );
  const [threshold, setThreshold] = useState(
    existingTrigger?.type === "numeric_above" || existingTrigger?.type === "numeric_below"
      ? existingTrigger.value
      : 24,
  );
  const [eventValue, setEventValue] = useState(
    existingTrigger?.type === "event_received" ? existingTrigger.value ?? "" : "",
  );
  const [time, setTime] = useState(
    existingTrigger?.type === "time" ? existingTrigger.time : "22:30",
  );
  const [triggerMode, setTriggerMode] = useState<HouseholdMode>(
    existingTrigger?.type === "household_mode_changed"
      ? existingTrigger.mode
      : "away",
  );
  const [triggerCamera, setTriggerCamera] = useState(
    existingTrigger?.type === "camera_event" ? existingTrigger.camera_id ?? "" : "",
  );
  const [cameraEventKind, setCameraEventKind] = useState<CameraEventKind>(
    existingTrigger?.type === "camera_event" ? existingTrigger.kind ?? "smart_detection" : "smart_detection",
  );
  const [cameraDetection, setCameraDetection] = useState<CameraDetectionKind | "any">(
    existingTrigger?.type === "camera_event" ? existingTrigger.detection ?? "any" : "person",
  );
  const [mediaDevice, setMediaDevice] = useState(
    existingTrigger?.type === "media_playback" ? existingTrigger.device_name ?? "" : "",
  );
  const [mediaState, setMediaState] = useState<MediaPlaybackState>(
    existingTrigger?.type === "media_playback" ? existingTrigger.state : "playing",
  );
  const [days, setDays] = useState(
    existingTrigger?.type === "time" ? existingTrigger.days : [],
  );
  const [conditionType, setConditionType] = useState<ConditionType>(
    automation?.conditions?.[0]?.type ?? "none",
  );
  const existingCondition = automation?.conditions?.[0];
  const [conditionCapability, setConditionCapability] = useState(
    existingCondition?.type === "comparison"
      ? existingCondition.capability_id
      : numericSensors[0]?.capability.id ?? "",
  );
  const [conditionLeftCapability, setConditionLeftCapability] = useState(
    existingCondition?.type === "capability_comparison"
      ? existingCondition.left_capability_id
      : numericSensors[0]?.capability.id ?? "",
  );
  const [conditionRightCapability, setConditionRightCapability] = useState(
    existingCondition?.type === "capability_comparison"
      ? existingCondition.right_capability_id
      : numericSensors[1]?.capability.id ?? numericSensors[0]?.capability.id ?? "",
  );
  const [conditionMargin, setConditionMargin] = useState(
    existingCondition?.type === "capability_comparison"
      ? existingCondition.margin
      : 2,
  );
  const [conditionValue, setConditionValue] = useState(
    existingCondition?.type === "comparison" &&
      typeof existingCondition.value === "number"
      ? existingCondition.value
      : 20,
  );
  const [conditionOperator, setConditionOperator] = useState<ConditionOperator>(
    existingCondition?.type === "comparison" ||
      existingCondition?.type === "capability_comparison"
      ? existingCondition.operator
      : "greater_than",
  );
  const [conditionRoom, setConditionRoom] = useState(
    existingCondition?.type === "room_occupancy"
      ? existingCondition.room_id
      : data.home.rooms[0]?.id ?? "",
  );
  const [conditionOccupied, setConditionOccupied] = useState(
    existingCondition?.type === "room_occupancy"
      ? existingCondition.occupied
      : true,
  );
  const [conditionMode, setConditionMode] = useState<HouseholdMode>(
    existingCondition?.type === "household_mode"
      ? existingCondition.mode
      : "home",
  );
  const [conditionStart, setConditionStart] = useState(
    existingCondition?.type === "time_range" ? existingCondition.start : "18:00",
  );
  const [conditionEnd, setConditionEnd] = useState(
    existingCondition?.type === "time_range" ? existingCondition.end : "23:59",
  );
  const [sunOffset, setSunOffset] = useState(
    existingCondition?.type === "sun_below_horizon" ? existingCondition.offset_minutes : 0,
  );
  const policy = automation?.policy;
  const [forSeconds, setForSeconds] = useState(policy?.for_seconds ?? 0);
  const [hysteresis, setHysteresis] = useState(policy?.hysteresis ?? 0);
  const [executionMode, setExecutionMode] = useState<AutomationExecutionMode>(
    policy?.execution_mode ?? "single",
  );
  const [maxRuntimeSeconds, setMaxRuntimeSeconds] = useState(
    policy?.max_runtime_seconds ?? 300,
  );
  const [retryAttempts, setRetryAttempts] = useState(policy?.retry_attempts ?? 0);
  const [retryDelaySeconds, setRetryDelaySeconds] = useState(
    policy?.retry_delay_seconds ?? 5,
  );
  const initialActions = automation?.actions.map<AutomationActionDraft>((action, draftId) => {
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
      speechDeviceId: action.type === "speak_announcement" ? action.device_id : speechDevices[0]?.id ?? "",
      speechLanguage: action.type === "speak_announcement" ? action.language ?? tts.data?.default_language ?? "en-gb" : tts.data?.default_language ?? "en-gb",
      speechSlow: action.type === "speak_announcement" ? action.slow : false,
      seconds: action.type === "delay" ? action.seconds : 30,
      value: action.type === "set_capability" ? action.value : true,
      conditionCapabilityId:
        comparison?.capability_id ?? numericSensors[0]?.capability.id ?? "",
      conditionOperator: comparison?.operator ?? "greater_than",
      conditionValue:
        typeof comparison?.value === "number" ? comparison.value : 20,
      timeoutSeconds: action.type === "wait_until" ? action.timeout_seconds : 300,
      thenSceneId: thenScene?.scene_id ?? data.scenes[0]?.id ?? "",
      elseSceneId: elseScene?.scene_id ?? "",
    };
  });
  const newActionDraft = (): AutomationActionDraft => ({
    draftId: Date.now(),
    type: "set_capability",
    capabilityId: controls[0]?.capability.id ?? "",
    message: "Haven took care of it.",
    notificationTitle: "",
    notificationPriority: "automatic",
    sceneId: data.scenes[0]?.id ?? "",
    restoreKey: "media_lounge",
    mediaDevice: media.data?.sessions[0]?.device_name ?? "",
    mediaCommand: "pause",
    speechDeviceId: speechDevices[0]?.id ?? "",
    speechLanguage: tts.data?.default_language ?? "en-gb",
    speechSlow: false,
    seconds: 30,
    value: initialControlValue(controls[0]?.capability),
    conditionCapabilityId: numericSensors[0]?.capability.id ?? "",
    conditionOperator: "greater_than",
    conditionValue: 20,
    timeoutSeconds: 300,
    thenSceneId: data.scenes[0]?.id ?? "",
    elseSceneId: "",
  });
  const [actions, setActions] = useState<AutomationActionDraft[]>(
    initialActions?.length
      ? initialActions
      : [newActionDraft()],
  );

  const updateAction = (index: number, patch: Partial<AutomationActionDraft>) =>
    setActions((current) =>
      current.map((action, item) => (item === index ? { ...action, ...patch } : action)),
    );

  const save = async () => {
    const trigger: AutomationTrigger = (() => {
      if (triggerType === "time") return { type: "time", time, days };
      if (triggerType === "household_mode_changed")
        return { type: "household_mode_changed", mode: triggerMode };
      if (triggerType === "camera_event")
        return {
          type: "camera_event",
          camera_id: triggerCamera || null,
          kind: cameraEventKind,
          detection: cameraEventKind === "smart_detection" && cameraDetection !== "any" ? cameraDetection : null,
        };
      if (triggerType === "media_playback")
        return { type: "media_playback", device_name: mediaDevice || null, state: mediaState };
      if (triggerType === "manual") return { type: "manual" };
      if (triggerType === "event_received")
        return {
          type: "event_received",
          capability_id: triggerCapability,
          value: eventValue.trim() || null,
        };
      if (triggerType === "numeric_above" || triggerType === "numeric_below")
        return { type: triggerType, capability_id: triggerCapability, value: threshold };
      return { type: triggerType, capability_id: triggerCapability };
    })();
    const conditions: AutomationCondition[] = (() => {
      if (conditionType === "comparison")
        return [
          {
            type: "comparison",
            capability_id: conditionCapability,
            operator: conditionOperator,
            value: conditionValue,
          },
        ];
      if (conditionType === "capability_comparison")
        return [
          {
            type: "capability_comparison",
            left_capability_id: conditionLeftCapability,
            operator: conditionOperator,
            right_capability_id: conditionRightCapability,
            margin: conditionMargin,
          },
        ];
      if (conditionType === "room_occupancy")
        return [
          {
            type: "room_occupancy",
            room_id: conditionRoom,
            occupied: conditionOccupied,
          },
        ];
      if (conditionType === "time_range")
        return [{ type: "time_range", start: conditionStart, end: conditionEnd }];
      if (conditionType === "household_mode")
        return [{ type: "household_mode", mode: conditionMode }];
      if (conditionType === "sun_below_horizon")
        return [{ type: "sun_below_horizon", offset_minutes: sunOffset }];
      return [];
    })();
    const mappedActions = actions.flatMap<AutomationAction>((action) => {
      if (action.type === "set_capability") {
        const control = controls.find(
          ({ capability }) => capability.id === action.capabilityId,
        );
        if (!control) return [];
        return [
          {
            type: "set_capability",
            device_id: control.device.id,
            capability_id: control.capability.id,
            value: action.value,
          },
        ];
      }
      if (action.type === "activate_scene")
        return [{ type: "activate_scene", scene_id: action.sceneId }];
      if (action.type === "activate_scene_with_restore")
        return [{ type: "activate_scene_with_restore", scene_id: action.sceneId, restore_key: action.restoreKey }];
      if (action.type === "restore_scene")
        return [{ type: "restore_scene", restore_key: action.restoreKey }];
      if (action.type === "control_media")
        return [{ type: "control_media", device_name: action.mediaDevice || null, command: action.mediaCommand }];
      if (action.type === "speak_announcement")
        return [{ type: "speak_announcement", device_id: action.speechDeviceId, message: action.message, language: action.speechLanguage || null, slow: action.speechSlow }];
      if (action.type === "create_notification")
        return [{
          type: "create_notification",
          title: action.notificationTitle.trim() || null,
          message: action.message,
          priority: action.notificationPriority === "automatic" ? null : action.notificationPriority,
        }];
      if (action.type === "delay") return [{ type: "delay", seconds: action.seconds }];
      const actionCondition: AutomationCondition = {
        type: "comparison",
        capability_id: action.conditionCapabilityId,
        operator: action.conditionOperator,
        value: action.conditionValue,
      };
      if (action.type === "wait_until")
        return [{
          type: "wait_until",
          condition: actionCondition,
          timeout_seconds: action.timeoutSeconds,
        }];
      if (action.type === "choose")
        return [{
          type: "choose",
          condition: actionCondition,
          then_actions: [{ type: "activate_scene", scene_id: action.thenSceneId }],
          else_actions: action.elseSceneId
            ? [{ type: "activate_scene", scene_id: action.elseSceneId }]
            : [],
        }];
      return [{ type: action.type, message: action.message }];
    });
    const input: AutomationInput = {
      name,
      enabled: automation?.enabled ?? true,
      trigger,
      conditions,
      actions: mappedActions,
      cooldown_seconds: automation?.cooldown_seconds ?? 300,
      policy: {
        for_seconds: forSeconds,
        hysteresis,
        execution_mode: executionMode,
        max_runtime_seconds: maxRuntimeSeconds,
        retry_attempts: retryAttempts,
        retry_delay_seconds: retryDelaySeconds,
      },
    };
    if (automation) await update.mutateAsync({ id: automation.id, input });
    else await create.mutateAsync(input);
    onClose();
  };
  const saving = create.isPending || update.isPending;
  const chooseTriggerType = (next: AutomationTrigger["type"]) => {
    setTriggerType(next);
    const first = next.startsWith("boolean")
      ? booleanSensors[0]
      : next === "event_received"
        ? eventSensors[0]
        : next === "capability_changed"
          ? sensors[0]
          : numericSensors[0];
    if (first) setTriggerCapability(first.capability.id);
  };

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] rule-editor [margin-bottom:18px] [padding:16px_18px] [&>label]:[display:grid] [&>label]:[gap:7px] [&>label]:[color:#758197] [&>label]:[font-size:11px] [&>label]:[font-weight:700] [&>label_input]:[border:1px_solid_#e1e5ec] [&>label_input]:[border-radius:10px] [&>label_input]:[background:#f8f9fc] [&>label_input]:[padding:10px_12px] [&>label_input]:[color:#182235] [&>label_input]:[outline:none] [&_input:focus]:[border-color:#3478f6] [&_input:focus]:[box-shadow:0_0_0_3px_#3478f618] [&_select:focus]:[border-color:#3478f6] [&_select:focus]:[box-shadow:0_0_0_3px_#3478f618] [[data-theme=dark]_&_input]:[color:var(--text)] [[data-theme=dark]_&_input]:[border-color:var(--separator)] [[data-theme=dark]_&_input]:[background:#121316] [[data-theme=dark]_&_select]:[color:var(--text)] [[data-theme=dark]_&_select]:[border-color:var(--separator)] [[data-theme=dark]_&_select]:[background:#121316] max-[720px]:[padding:13px] max-[720px]:[overflow:hidden] [&_input]:[border-color:var(--separator)] [&_input]:[border-radius:var(--control-radius)] [&_input]:[color:var(--text)] [&_input]:[background:var(--surface-muted)] [&_select]:[border-color:var(--separator)] [&_select]:[border-radius:var(--control-radius)] [&_select]:[color:var(--text)] [&_select]:[background:var(--surface-muted)]">
      <div className="rule-heading [display:flex] [gap:13px] [align-items:center] [margin-bottom:22px] [&>span]:[display:grid] [&>span]:[place-items:center] [&>span]:[width:43px] [&>span]:[height:43px] [&>span]:[border-radius:13px] [&>span]:[background:#eaf1ff] [&>span]:[color:#3478f6] [&_h2]:[margin:0] [&_h2]:[font-size:17px] [&_p]:[margin:3px_0_0] [&_p]:[color:#8792a3] [&_p]:[font-size:12px] [&>button]:[margin-left:auto] [&>button]:[flex:0_0_auto] [&>button]:[display:grid] [&>button]:[place-items:center] [&>button]:[width:36px] [&>button]:[height:36px] [&>button]:[padding:0] [[data-theme=dark]_&>span]:[color:#79a8ff] [[data-theme=dark]_&>span]:[background:#292a2f] max-[720px]:[&>div]:[min-width:0]">
        <span><Workflow /></span>
        <div>
          <h2>{automation ? "Edit automation" : "Create an automation"}</h2>
          <p>Describe when Haven should act, not the protocol underneath it.</p>
        </div>
        <button className="icon-action [&_svg]:[width:16px] [display:grid] [place-items:center]" onClick={onClose} aria-label="Close automation editor">
          <X />
        </button>
      </div>
      <label>
        Name
        <input value={name} onChange={(event) => setName(event.target.value)} />
      </label>
      <AutomationTriggerFields
        booleanSensors={booleanSensors}
        cameraDetection={cameraDetection}
        cameraEventKind={cameraEventKind}
        cameras={cameras.data ?? []}
        days={days}
        eventSensors={eventSensors}
        eventValue={eventValue}
        mediaDevice={mediaDevice}
        mediaSessions={media.data?.sessions ?? []}
        mediaState={mediaState}
        numericSensors={numericSensors}
        onCameraDetectionChange={setCameraDetection}
        onCameraEventKindChange={setCameraEventKind}
        onDaysChange={setDays}
        onEventValueChange={setEventValue}
        onMediaDeviceChange={setMediaDevice}
        onMediaStateChange={setMediaState}
        onThresholdChange={setThreshold}
        onTimeChange={setTime}
        onTriggerCameraChange={setTriggerCamera}
        onTriggerCapabilityChange={setTriggerCapability}
        onTriggerModeChange={setTriggerMode}
        onTriggerTypeChange={chooseTriggerType}
        sensors={sensors}
        threshold={threshold}
        time={time}
        triggerCamera={triggerCamera}
        triggerCapability={triggerCapability}
        triggerMode={triggerMode}
        triggerType={triggerType}
      />
      <AutomationConditionFields
        conditionCapability={conditionCapability}
        conditionEnd={conditionEnd}
        conditionLeftCapability={conditionLeftCapability}
        conditionMargin={conditionMargin}
        conditionMode={conditionMode}
        conditionOccupied={conditionOccupied}
        conditionOperator={conditionOperator}
        conditionRightCapability={conditionRightCapability}
        conditionRoom={conditionRoom}
        conditionStart={conditionStart}
        conditionType={conditionType}
        conditionValue={conditionValue}
        numericSensors={numericSensors}
        onConditionCapabilityChange={setConditionCapability}
        onConditionEndChange={setConditionEnd}
        onConditionLeftCapabilityChange={setConditionLeftCapability}
        onConditionMarginChange={setConditionMargin}
        onConditionModeChange={setConditionMode}
        onConditionOccupiedChange={setConditionOccupied}
        onConditionOperatorChange={setConditionOperator}
        onConditionRightCapabilityChange={setConditionRightCapability}
        onConditionRoomChange={setConditionRoom}
        onConditionStartChange={setConditionStart}
        onConditionTypeChange={setConditionType}
        onConditionValueChange={setConditionValue}
        onSunOffsetChange={setSunOffset}
        rooms={data.home.rooms}
        sunOffset={sunOffset}
      />
      <AutomationReliabilityFields
        executionMode={executionMode}
        forSeconds={forSeconds}
        hysteresis={hysteresis}
        maxRuntimeSeconds={maxRuntimeSeconds}
        onExecutionModeChange={setExecutionMode}
        onForSecondsChange={setForSeconds}
        onHysteresisChange={setHysteresis}
        onMaxRuntimeSecondsChange={setMaxRuntimeSeconds}
        onRetryAttemptsChange={setRetryAttempts}
        onRetryDelaySecondsChange={setRetryDelaySeconds}
        retryAttempts={retryAttempts}
        retryDelaySeconds={retryDelaySeconds}
        triggerType={triggerType}
      />
      <AutomationActionsFields
        actions={actions}
        controls={controls}
        mediaSessions={media.data?.sessions ?? []}
        speechDevices={speechDevices}
        speechLanguages={tts.data?.supported_languages ?? ["en-gb"]}
        numericSensors={numericSensors}
        onAdd={() => setActions((current) => [...current, newActionDraft()])}
        onRemove={(index) =>
          setActions((current) => current.filter((_, item) => item !== index))
        }
        onUpdate={updateAction}
        scenes={data.scenes}
      />
      {(create.error || update.error) && <p role="alert">Haven couldn’t save this automation. Check each step and try again.</p>}
      <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600] save-rule [display:flex] [align-items:center] [gap:7px] [margin:18px_0_0_auto] [min-height:34px] [border:1px_solid_#0062db] [border-radius:var(--control-radius)] [background:var(--accent)] [font-size:11px] [font-weight:600]" disabled={saving || !name.trim() || !actions.length} onClick={save}>{saving ? "Saving…" : "Save automation"}</button>
    </section>
  );
}
