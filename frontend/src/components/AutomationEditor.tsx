import { useMemo, useState } from "react";
import { Plus, Workflow, X } from "lucide-react";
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
  MediaControlAction,
  MediaPlaybackState,
  Value,
} from "../types";
import { useCreateAutomation } from "../queries/useCreateAutomation";
import { useUpdateAutomation } from "../queries/useUpdateAutomation";
import { useCamerasQuery } from "../queries/useCamerasQuery";
import { useMediaQuery } from "../queries/useMediaQuery";

type ActionDraft = {
  type: AutomationAction["type"];
  capabilityId: string;
  message: string;
  sceneId: string;
  restoreKey: string;
  mediaDevice: string;
  mediaCommand: MediaControlAction;
  seconds: number;
  value: Value;
  conditionCapabilityId: string;
  conditionOperator: "equal" | "not_equal" | "greater_than" | "less_than";
  conditionValue: number;
  timeoutSeconds: number;
  thenSceneId: string;
  elseSceneId: string;
};

function initialControlValue(capability?: { value: Value; options: string[] }): Value {
  if (!capability) return true;
  if (Array.isArray(capability.value)) {
    return capability.value.length ? capability.value : capability.options.slice(0, 1);
  }
  if (typeof capability.value === "string" && capability.options.length) {
    return capability.options[0];
  }
  return capability.value;
}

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
  const sensors = useMemo(
    () =>
      data.home.rooms.flatMap((room) =>
        room.devices.flatMap((device) =>
          device.capabilities.map((capability) => ({ room, device, capability })),
        ),
      ),
    [data.home.rooms],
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
  const controls = sensors.filter(({ capability }) => capability.writable);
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
  const [triggerMode, setTriggerMode] = useState<
    "home" | "away" | "night" | "holiday"
  >(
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
  const [conditionType, setConditionType] = useState<
    AutomationCondition["type"] | "none"
  >(automation?.conditions?.[0]?.type ?? "none");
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
  const [conditionOperator, setConditionOperator] = useState<
    "equal" | "not_equal" | "greater_than" | "less_than"
  >(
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
  const [conditionMode, setConditionMode] = useState<
    "home" | "away" | "night" | "holiday"
  >(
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
  const initialActions = automation?.actions.map<ActionDraft>((action) => {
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
      type: action.type,
      capabilityId: action.type === "set_capability" ? action.capability_id : "",
      message:
        action.type === "create_notification" || action.type === "log_event"
          ? action.message
          : "",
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
  const newActionDraft = (): ActionDraft => ({
    type: "set_capability",
    capabilityId: controls[0]?.capability.id ?? "",
    message: "Haven took care of it.",
    sceneId: data.scenes[0]?.id ?? "",
    restoreKey: "media_lounge",
    mediaDevice: media.data?.sessions[0]?.device_name ?? "",
    mediaCommand: "pause",
    seconds: 30,
    value: initialControlValue(controls[0]?.capability),
    conditionCapabilityId: numericSensors[0]?.capability.id ?? "",
    conditionOperator: "greater_than",
    conditionValue: 20,
    timeoutSeconds: 300,
    thenSceneId: data.scenes[0]?.id ?? "",
    elseSceneId: "",
  });
  const [actions, setActions] = useState<ActionDraft[]>(
    initialActions?.length
      ? initialActions
      : [newActionDraft()],
  );

  const updateAction = (index: number, patch: Partial<ActionDraft>) =>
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
    <section className="panel rule-editor">
      <div className="rule-heading">
        <span><Workflow /></span>
        <div>
          <h2>{automation ? "Edit automation" : "Create an automation"}</h2>
          <p>Describe when Haven should act, not the protocol underneath it.</p>
        </div>
        <button className="icon-action" onClick={onClose} aria-label="Close automation editor">
          <X />
        </button>
      </div>
      <label>
        Name
        <input value={name} onChange={(event) => setName(event.target.value)} />
      </label>
      <div className="rule-line">
        <strong>WHEN</strong>
        <select aria-label="Trigger type" value={triggerType} onChange={(event) => chooseTriggerType(event.target.value as AutomationTrigger["type"])}>
          <option value="numeric_above">a value rises above</option>
          <option value="numeric_below">a value falls below</option>
          <option value="capability_changed">a value changes</option>
          <option value="boolean_became_true">something becomes active</option>
          <option value="boolean_became_false">something becomes inactive</option>
          <option value="event_received">a device event is received</option>
          <option value="time">it is a scheduled time</option>
          <option value="household_mode_changed">the household mode changes</option>
          <option value="camera_event">a camera reports activity</option>
          <option value="media_playback">Jellyfin playback changes</option>
          <option value="manual">I run it manually</option>
        </select>
        {triggerType === "time" ? (
          <div className="rule-stack">
            <input aria-label="Scheduled time" type="time" value={time} onChange={(event) => setTime(event.target.value)} />
            <div className="weekday-picker" aria-label="Scheduled days">
              {["mon", "tue", "wed", "thu", "fri", "sat", "sun"].map((day) => (
                <button
                  type="button"
                  className={days.includes(day) ? "selected" : ""}
                  aria-pressed={days.includes(day)}
                  onClick={() => setDays((current) => current.includes(day) ? current.filter((item) => item !== day) : [...current, day])}
                  key={day}
                >{day.slice(0, 1).toUpperCase()}</button>
              ))}
            </div>
          </div>
        ) : triggerType === "household_mode_changed" ? (
          <select aria-label="Trigger household mode" value={triggerMode} onChange={(event) => setTriggerMode(event.target.value as typeof triggerMode)}>
            <option value="home">Home</option>
            <option value="away">Away</option>
            <option value="night">Night</option>
            <option value="holiday">Holiday</option>
          </select>
        ) : triggerType === "camera_event" ? (
          <div className="rule-stack">
            <select aria-label="Trigger camera" value={triggerCamera} onChange={(event) => setTriggerCamera(event.target.value)}>
              <option value="">Any camera</option>
              {(cameras.data ?? []).map((camera) => <option value={camera.id} key={camera.id}>{camera.name}</option>)}
            </select>
            <select aria-label="Camera event type" value={cameraEventKind} onChange={(event) => setCameraEventKind(event.target.value as CameraEventKind)}>
              <option value="smart_detection">detects an object or sound</option>
              <option value="motion">detects motion</option>
              <option value="doorbell">doorbell rings</option>
              <option value="camera_connected">comes online</option>
              <option value="camera_disconnected">goes offline</option>
            </select>
            {cameraEventKind === "smart_detection" && <select aria-label="Camera detection" value={cameraDetection} onChange={(event) => setCameraDetection(event.target.value as CameraDetectionKind | "any")}>
              <option value="any">anything recognised</option>
              <option value="person">a person</option>
              <option value="vehicle">a vehicle</option>
              <option value="animal">an animal</option>
              <option value="package">a package</option>
              <option value="smoke_alarm">a smoke alarm</option>
              <option value="carbon_monoxide_alarm">a carbon monoxide alarm</option>
              <option value="baby_cry">a baby crying</option>
            </select>}
          </div>
        ) : triggerType === "media_playback" ? (
          <div className="rule-stack">
            <select aria-label="Media player" value={mediaDevice} onChange={(event) => setMediaDevice(event.target.value)}>
              <option value="">Any Jellyfin player</option>
              {[...new Set((media.data?.sessions ?? []).map((session) => session.device_name))].map((device) => <option value={device} key={device}>{device}</option>)}
            </select>
            <select aria-label="Playback state" value={mediaState} onChange={(event) => setMediaState(event.target.value as MediaPlaybackState)}>
              <option value="playing">starts playing</option>
              <option value="paused">is paused</option>
              <option value="stopped">stops playing</option>
            </select>
          </div>
        ) : triggerType !== "manual" ? (
          <>
            <select value={triggerCapability} onChange={(event) => setTriggerCapability(event.target.value)}>
              {(triggerType.startsWith("boolean") ? booleanSensors : triggerType === "capability_changed" ? sensors : triggerType === "event_received" ? eventSensors : numericSensors).map(({ room, device, capability }) => (
                <option value={capability.id} key={capability.id}>{room.name} · {device.name} · {capability.name}</option>
              ))}
            </select>
            {triggerType.startsWith("numeric") && (
              <input aria-label="Threshold" type="number" value={threshold} onChange={(event) => setThreshold(Number(event.target.value))} />
            )}
            {triggerType === "event_received" && (
              <input
                aria-label="Event value"
                onChange={(event) => setEventValue(event.target.value)}
                placeholder="any event"
                value={eventValue}
              />
            )}
          </>
        ) : <span>from Haven</span>}
      </div>
      <div className="rule-line condition">
        <strong>AND</strong>
        <select aria-label="Condition type" value={conditionType} onChange={(event) => setConditionType(event.target.value as AutomationCondition["type"] | "none")}>
          <option value="none">no extra condition</option>
          <option value="comparison">a value meets a fixed level</option>
          <option value="capability_comparison">one live value compares with another</option>
          <option value="room_occupancy">a room is occupied</option>
          <option value="time_range">it is within a time range</option>
          <option value="household_mode">the household is home</option>
          <option value="sun_below_horizon">the sun is below the horizon</option>
        </select>
        {conditionType === "comparison" && <>
          <select value={conditionCapability} onChange={(event) => setConditionCapability(event.target.value)}>{numericSensors.map(({ room, device, capability }) => <option value={capability.id} key={capability.id}>{room.name} · {device.name}</option>)}</select>
          <select aria-label="Condition operator" value={conditionOperator} onChange={(event) => setConditionOperator(event.target.value as typeof conditionOperator)}>
            <option value="equal">equals</option>
            <option value="not_equal">does not equal</option>
            <option value="greater_than">is above</option>
            <option value="less_than">is below</option>
          </select>
          <input aria-label="Condition value" type="number" value={conditionValue} onChange={(event) => setConditionValue(Number(event.target.value))} />
        </>}
        {conditionType === "capability_comparison" && <>
          <select aria-label="Left comparison capability" value={conditionLeftCapability} onChange={(event) => setConditionLeftCapability(event.target.value)}>{numericSensors.map(({ room, device, capability }) => <option value={capability.id} key={capability.id}>{room.name} · {device.name} · {capability.name}</option>)}</select>
          <select aria-label="Condition operator" value={conditionOperator} onChange={(event) => setConditionOperator(event.target.value as typeof conditionOperator)}>
            <option value="greater_than">is higher than by at least</option>
            <option value="less_than">is lower than by at least</option>
            <option value="equal">is within</option>
            <option value="not_equal">differs by more than</option>
          </select>
          <select aria-label="Right comparison capability" value={conditionRightCapability} onChange={(event) => setConditionRightCapability(event.target.value)}>{numericSensors.map(({ room, device, capability }) => <option value={capability.id} key={capability.id}>{room.name} · {device.name} · {capability.name}</option>)}</select>
          <input aria-label="Comparison margin" min="0" step="0.1" type="number" value={conditionMargin} onChange={(event) => setConditionMargin(Number(event.target.value))} />
        </>}
        {conditionType === "room_occupancy" && <><select value={conditionRoom} onChange={(event) => setConditionRoom(event.target.value)}>{data.home.rooms.map((room) => <option value={room.id} key={room.id}>{room.name}</option>)}</select><select aria-label="Occupancy state" value={conditionOccupied ? "occupied" : "empty"} onChange={(event) => setConditionOccupied(event.target.value === "occupied")}><option value="occupied">is occupied</option><option value="empty">is empty</option></select></>}
        {conditionType === "time_range" && <><input aria-label="Condition start" type="time" value={conditionStart} onChange={(event) => setConditionStart(event.target.value)} /><input aria-label="Condition end" type="time" value={conditionEnd} onChange={(event) => setConditionEnd(event.target.value)} /></>}
        {conditionType === "household_mode" && <select aria-label="Household mode" value={conditionMode} onChange={(event) => setConditionMode(event.target.value as typeof conditionMode)}><option value="home">Home</option><option value="away">Away</option><option value="night">Night</option><option value="holiday">Holiday</option></select>}
        {conditionType === "sun_below_horizon" && <><input aria-label="Sunset offset" type="number" min="-180" max="180" value={sunOffset} onChange={(event) => setSunOffset(Number(event.target.value))} /><span>minutes after sunset</span></>}
      </div>
      <div className="rule-line reliability">
        <strong>BEHAVIOUR</strong>
        <div className="reliability-grid">
          {(triggerType.startsWith("numeric") || triggerType.startsWith("boolean")) && (
            <label>
              Confirm for
              <span><input aria-label="Trigger confirmation seconds" type="number" min="0" max="86400" value={forSeconds} onChange={(event) => setForSeconds(Number(event.target.value))} /> seconds</span>
            </label>
          )}
          {triggerType.startsWith("numeric") && (
            <label>
              Reset margin
              <span><input aria-label="Trigger hysteresis" type="number" min="0" step="0.1" value={hysteresis} onChange={(event) => setHysteresis(Number(event.target.value))} /> from threshold</span>
            </label>
          )}
          <label>
            If already running
            <select aria-label="Execution mode" value={executionMode} onChange={(event) => setExecutionMode(event.target.value as AutomationExecutionMode)}>
              <option value="single">Ignore the new trigger</option>
              <option value="restart">Restart with the latest trigger</option>
              <option value="queued">Queue every trigger</option>
            </select>
          </label>
          <label>
            Stop after
            <span><input aria-label="Maximum runtime seconds" type="number" min="1" max="86400" value={maxRuntimeSeconds} onChange={(event) => setMaxRuntimeSeconds(Number(event.target.value))} /> seconds</span>
          </label>
          <label>
            Retry failed actions
            <select aria-label="Retry attempts" value={retryAttempts} onChange={(event) => setRetryAttempts(Number(event.target.value))}>
              <option value={0}>Never</option>
              <option value={1}>Once</option>
              <option value={2}>Twice</option>
              <option value={3}>Three times</option>
            </select>
          </label>
          {retryAttempts > 0 && (
            <label>
              Wait between retries
              <span><input aria-label="Retry delay seconds" type="number" min="0" max="3600" value={retryDelaySeconds} onChange={(event) => setRetryDelaySeconds(Number(event.target.value))} /> seconds</span>
            </label>
          )}
        </div>
      </div>
      <div className="rule-line then">
        <strong>THEN</strong>
        <div className="rule-stack">
          {actions.map((action, index) => (
            <div className="rule-choice" key={index}>
              <select value={action.type} onChange={(event) => updateAction(index, { type: event.target.value as AutomationAction["type"] })} aria-label={`Action ${index + 1} type`}>
                <option value="set_capability">set a device</option>
                <option value="activate_scene">activate a scene</option>
                <option value="activate_scene_with_restore">activate a scene and remember the room</option>
                <option value="restore_scene">restore the remembered room</option>
                <option value="control_media">control media playback</option>
                <option value="create_notification">send a notification</option>
                <option value="delay">wait</option>
                <option value="wait_until">wait until a condition is true</option>
                <option value="choose">choose a scene from a condition</option>
                <option value="log_event">record an activity</option>
              </select>
              {action.type === "set_capability" && <select value={action.capabilityId} onChange={(event) => {
                const selected = controls.find(({ capability }) => capability.id === event.target.value);
                updateAction(index, {
                  capabilityId: event.target.value,
                  value: initialControlValue(selected?.capability),
                });
              }}>{controls.map(({ room, device, capability }) => <option value={capability.id} key={capability.id}>{room.name} · {device.name} · {capability.name}</option>)}</select>}
              {action.type === "set_capability" && (() => {
                const control = controls.find(({ capability }) => capability.id === action.capabilityId);
                if (!control) return null;
                if (typeof control.capability.value === "boolean") {
                  return <select aria-label={`Action ${index + 1} value`} value={action.value === false ? "off" : "on"} onChange={(event) => updateAction(index, { value: event.target.value === "on" })}><option value="on">On</option><option value="off">Off</option></select>;
                }
                if (typeof control.capability.value === "number") {
                  return <input aria-label={`Action ${index + 1} value`} type="number" value={typeof action.value === "number" ? action.value : control.capability.value} onChange={(event) => updateAction(index, { value: Number(event.target.value) })} />;
                }
                if (Array.isArray(control.capability.value)) {
                  return <select multiple aria-label={`Action ${index + 1} value`} value={Array.isArray(action.value) ? action.value : []} onChange={(event) => updateAction(index, { value: Array.from(event.target.selectedOptions, (option) => option.value) })}>{control.capability.options.map((option) => <option key={option} value={option}>{option.replaceAll("_", " ")}</option>)}</select>;
                }
                if (control.capability.options.length) {
                  return <select aria-label={`Action ${index + 1} value`} value={typeof action.value === "string" ? action.value : control.capability.options[0]} onChange={(event) => updateAction(index, { value: event.target.value })}>{control.capability.options.map((option) => <option key={option} value={option}>{option.replaceAll("_", " ")}</option>)}</select>;
                }
                return <input aria-label={`Action ${index + 1} value`} type="text" value={typeof action.value === "string" ? action.value : ""} onChange={(event) => updateAction(index, { value: event.target.value })} />;
              })()}
              {(action.type === "activate_scene" || action.type === "activate_scene_with_restore") && <select aria-label={`Action ${index + 1} scene`} value={action.sceneId} onChange={(event) => updateAction(index, { sceneId: event.target.value })}>{data.scenes.map((scene) => <option value={scene.id} key={scene.id}>{scene.name}</option>)}</select>}
              {(action.type === "activate_scene_with_restore" || action.type === "restore_scene") && <input aria-label={`Action ${index + 1} restore key`} value={action.restoreKey} onChange={(event) => updateAction(index, { restoreKey: event.target.value })} placeholder="media_lounge" />}
              {action.type === "control_media" && <><select aria-label={`Action ${index + 1} media player`} value={action.mediaDevice} onChange={(event) => updateAction(index, { mediaDevice: event.target.value })}><option value="">Any active player</option>{media.data?.sessions.map((session) => <option value={session.device_name} key={session.id}>{session.device_name}</option>)}</select><select aria-label={`Action ${index + 1} media command`} value={action.mediaCommand} onChange={(event) => updateAction(index, { mediaCommand: event.target.value as MediaControlAction })}><option value="pause">Pause</option><option value="resume">Resume</option><option value="stop">Stop</option></select></>}
              {(action.type === "create_notification" || action.type === "log_event") && <input aria-label={`Action ${index + 1} message`} value={action.message} onChange={(event) => updateAction(index, { message: event.target.value })} />}
              {action.type === "delay" && <><input aria-label={`Action ${index + 1} delay`} type="number" min="0" value={action.seconds} onChange={(event) => updateAction(index, { seconds: Number(event.target.value) })} /><span>seconds</span></>}
              {(action.type === "wait_until" || action.type === "choose") && <>
                <select aria-label={`Action ${index + 1} condition capability`} value={action.conditionCapabilityId} onChange={(event) => updateAction(index, { conditionCapabilityId: event.target.value })}>{numericSensors.map(({ room, device, capability }) => <option value={capability.id} key={capability.id}>{room.name} · {device.name} · {capability.name}</option>)}</select>
                <select aria-label={`Action ${index + 1} condition operator`} value={action.conditionOperator} onChange={(event) => updateAction(index, { conditionOperator: event.target.value as ActionDraft["conditionOperator"] })}><option value="equal">equals</option><option value="not_equal">does not equal</option><option value="greater_than">is above</option><option value="less_than">is below</option></select>
                <input aria-label={`Action ${index + 1} condition value`} type="number" value={action.conditionValue} onChange={(event) => updateAction(index, { conditionValue: Number(event.target.value) })} />
              </>}
              {action.type === "wait_until" && <><input aria-label={`Action ${index + 1} timeout`} type="number" min="1" max="86400" value={action.timeoutSeconds} onChange={(event) => updateAction(index, { timeoutSeconds: Number(event.target.value) })} /><span>second timeout</span></>}
              {action.type === "choose" && <div className="branch-scenes">
                <label>If true <select aria-label={`Action ${index + 1} then scene`} value={action.thenSceneId} onChange={(event) => updateAction(index, { thenSceneId: event.target.value })}>{data.scenes.map((scene) => <option value={scene.id} key={scene.id}>{scene.name}</option>)}</select></label>
                <label>Otherwise <select aria-label={`Action ${index + 1} else scene`} value={action.elseSceneId} onChange={(event) => updateAction(index, { elseSceneId: event.target.value })}><option value="">Do nothing</option>{data.scenes.map((scene) => <option value={scene.id} key={scene.id}>{scene.name}</option>)}</select></label>
              </div>}
              {actions.length > 1 && <button className="rule-remove" onClick={() => setActions((current) => current.filter((_, item) => item !== index))} aria-label={`Remove action ${index + 1}`}><X /></button>}
            </div>
          ))}
          <button className="rule-add" onClick={() => setActions((current) => [...current, newActionDraft()])}><Plus /> Add action</button>
        </div>
      </div>
      {(create.error || update.error) && <p role="alert">Haven couldn’t save this automation. Check each step and try again.</p>}
      <button className="primary save-rule" disabled={saving || !name.trim() || !actions.length} onClick={save}>{saving ? "Saving…" : "Save automation"}</button>
    </section>
  );
}
