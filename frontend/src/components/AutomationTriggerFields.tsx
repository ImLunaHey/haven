import type {
  AutomationTrigger,
  CameraDetectionKind,
  CameraDevice,
  CameraEventKind,
  MediaPlaybackState,
  MediaSession,
} from "../types";
import { readNumberInput } from "../utils/inputNumbers";
import type { AutomationSensor, HouseholdMode } from "./automationEditorModel";

interface AutomationTriggerFieldsProps {
  triggerType: AutomationTrigger["type"];
  triggerCapability: string;
  threshold: number;
  eventValue: string;
  time: string;
  days: string[];
  triggerMode: HouseholdMode;
  triggerCamera: string;
  cameraEventKind: CameraEventKind;
  cameraDetection: CameraDetectionKind | "any";
  mediaDevice: string;
  mediaState: MediaPlaybackState;
  sensors: AutomationSensor[];
  numericSensors: AutomationSensor[];
  booleanSensors: AutomationSensor[];
  eventSensors: AutomationSensor[];
  cameras: CameraDevice[];
  mediaSessions: MediaSession[];
  onTriggerTypeChange: (value: AutomationTrigger["type"]) => void;
  onTriggerCapabilityChange: (value: string) => void;
  onThresholdChange: (value: number) => void;
  onEventValueChange: (value: string) => void;
  onTimeChange: (value: string) => void;
  onDaysChange: (value: string[]) => void;
  onTriggerModeChange: (value: HouseholdMode) => void;
  onTriggerCameraChange: (value: string) => void;
  onCameraEventKindChange: (value: CameraEventKind) => void;
  onCameraDetectionChange: (value: CameraDetectionKind | "any") => void;
  onMediaDeviceChange: (value: string) => void;
  onMediaStateChange: (value: MediaPlaybackState) => void;
}

const weekdays = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
const weekdayNames: Record<string, string> = {
  mon: "Monday",
  tue: "Tuesday",
  wed: "Wednesday",
  thu: "Thursday",
  fri: "Friday",
  sat: "Saturday",
  sun: "Sunday",
};

export default function AutomationTriggerFields(props: AutomationTriggerFieldsProps) {
  const {
    triggerType,
    triggerCapability,
    threshold,
    eventValue,
    time,
    days,
    triggerMode,
    triggerCamera,
    cameraEventKind,
    cameraDetection,
    mediaDevice,
    mediaState,
    sensors,
    numericSensors,
    booleanSensors,
    eventSensors,
    cameras,
    mediaSessions,
  } = props;
  const capabilityOptions = triggerType.startsWith("boolean")
    ? booleanSensors
    : triggerType === "capability_changed"
      ? sensors
      : triggerType === "event_received"
        ? eventSensors
        : numericSensors;
  const selectedEventCapability = eventSensors.find(({ capability }) => capability.id === triggerCapability)?.capability;

  return (
    <div className="rule-line [&_select]:[border:1px_solid_#e1e5ec] [&_select]:[border-radius:10px] [&_select]:[background:#f8f9fc] [&_select]:[padding:10px_12px] [&_select]:[color:#182235] [&_select]:[outline:none] [&_input]:[border:1px_solid_#e1e5ec] [&_input]:[border-radius:10px] [&_input]:[background:#f8f9fc] [&_input]:[padding:10px_12px] [&_input]:[color:#182235] [&_input]:[outline:none] [display:flex] [align-items:center] [gap:10px] [margin-top:14px] [padding:15px] [border-radius:var(--control-radius)] [background:var(--surface-muted)] [&_strong]:[font-size:10px] [&_strong]:[letter-spacing:1px] [&_strong]:[color:#3478f6] [&_strong]:[width:48px] [&_input]:[width:76px] [&.then_strong]:[color:#8d55d8] [[data-theme=dark]_&]:[background:var(--surface-muted)] max-[720px]:[display:grid] max-[720px]:[grid-template-columns:minmax(0,1fr)] max-[720px]:[align-items:stretch] max-[720px]:[&_select]:[width:100%] max-[720px]:[&_select]:[min-width:0] max-[720px]:[&_select]:[max-width:100%] max-[720px]:[&_input]:[width:100%] max-[720px]:[&_input]:[min-width:0] max-[720px]:[&_input]:[max-width:100%] max-[720px]:[&>strong]:[width:auto] max-[720px]:[&>strong]:[padding-top:0] max-[720px]:[&>.rule-stack]:[width:100%]">
      <strong>WHEN</strong>
      <select
        aria-label="Trigger type"
        value={triggerType}
        onChange={(event) => props.onTriggerTypeChange(event.target.value as AutomationTrigger["type"])}
      >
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
        <div className="rule-stack [display:grid] [flex:1] [gap:8px]">
          <input aria-label="Scheduled time" type="time" value={time} onChange={(event) => props.onTimeChange(event.target.value)} />
          <div className="weekday-picker [display:flex] [gap:5px] [flex-wrap:wrap] [&_button]:[width:30px] [&_button]:[height:30px] [&_button]:[border:0] [&_button]:[border-radius:9px] [&_button]:[background:var(--surface)] [&_button]:[color:var(--text-muted)] [&_button]:[font-size:10px] [&_button]:[font-weight:700] [&_button.selected]:[background:var(--accent)] [&_button.selected]:[color:white]" aria-label="Scheduled days">
            {weekdays.map((day) => (
              <button
                type="button"
                className={days.includes(day) ? "selected" : ""}
                aria-label={weekdayNames[day]}
                aria-pressed={days.includes(day)}
                onClick={() => props.onDaysChange(days.includes(day) ? days.filter((item) => item !== day) : [...days, day])}
                key={day}
              >
                {day.slice(0, 1).toUpperCase()}
              </button>
            ))}
          </div>
        </div>
      ) : triggerType === "household_mode_changed" ? (
        <select aria-label="Trigger household mode" value={triggerMode} onChange={(event) => props.onTriggerModeChange(event.target.value as HouseholdMode)}>
          <option value="home">Home</option>
          <option value="away">Away</option>
          <option value="night">Night</option>
          <option value="holiday">Holiday</option>
        </select>
      ) : triggerType === "camera_event" ? (
        <div className="rule-stack [display:grid] [flex:1] [gap:8px]">
          <select aria-label="Trigger camera" value={triggerCamera} onChange={(event) => props.onTriggerCameraChange(event.target.value)}>
            <option value="">Any camera</option>
            {cameras.map((camera) => <option value={camera.id} key={camera.id}>{camera.name}</option>)}
          </select>
          <select aria-label="Camera event type" value={cameraEventKind} onChange={(event) => props.onCameraEventKindChange(event.target.value as CameraEventKind)}>
            <option value="smart_detection">detects an object or sound</option>
            <option value="motion">detects motion</option>
            <option value="doorbell">doorbell rings</option>
            <option value="camera_connected">comes online</option>
            <option value="camera_disconnected">goes offline</option>
          </select>
          {cameraEventKind === "smart_detection" && (
            <select aria-label="Camera detection" value={cameraDetection} onChange={(event) => props.onCameraDetectionChange(event.target.value as CameraDetectionKind | "any")}>
              <option value="any">anything recognised</option>
              <option value="person">a person</option>
              <option value="vehicle">a vehicle</option>
              <option value="animal">an animal</option>
              <option value="package">a package</option>
              <option value="smoke_alarm">a smoke alarm</option>
              <option value="carbon_monoxide_alarm">a carbon monoxide alarm</option>
              <option value="baby_cry">a baby crying</option>
            </select>
          )}
        </div>
      ) : triggerType === "media_playback" ? (
        <div className="rule-stack [display:grid] [flex:1] [gap:8px]">
          <select aria-label="Media player" value={mediaDevice} onChange={(event) => props.onMediaDeviceChange(event.target.value)}>
            <option value="">Any Jellyfin player</option>
            {[...new Set(mediaSessions.map((session) => session.device_name))].map((device) => <option value={device} key={device}>{device}</option>)}
          </select>
          <select aria-label="Playback state" value={mediaState} onChange={(event) => props.onMediaStateChange(event.target.value as MediaPlaybackState)}>
            <option value="playing">starts playing</option>
            <option value="paused">is paused</option>
            <option value="stopped">stops playing</option>
          </select>
        </div>
      ) : triggerType !== "manual" ? (
        <>
          <select aria-label="Trigger capability" value={triggerCapability} onChange={(event) => props.onTriggerCapabilityChange(event.target.value)}>
            {capabilityOptions.map(({ locationName, device, capability }) => (
              <option value={capability.id} key={capability.id}>{locationName} · {device.name} · {capability.name}</option>
            ))}
          </select>
          {triggerType.startsWith("numeric") && (
            <input aria-label="Threshold" type="number" value={threshold} onChange={(event) => props.onThresholdChange(readNumberInput(event.currentTarget, threshold))} />
          )}
          {triggerType === "event_received" && (
            selectedEventCapability?.kind === "dimmer_event" ? (
              <select aria-label="Event value" onChange={(event) => props.onEventValueChange(event.target.value)} value={["", "clockwise_*", "counterclockwise_*"].includes(eventValue) ? eventValue : ""}>
                <option value="">turns either direction</option>
                <option value="clockwise_*">turns clockwise</option>
                <option value="counterclockwise_*">turns counterclockwise</option>
              </select>
            ) : (
              <input aria-label="Event value" onChange={(event) => props.onEventValueChange(event.target.value)} placeholder="any event" value={eventValue} />
            )
          )}
        </>
      ) : <span>from Haven</span>}
    </div>
  );
}
