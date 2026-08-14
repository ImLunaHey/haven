import type { Room } from "../types";
import type { AutomationCondition } from "../types";
import { readNumberInput } from "../utils/inputNumbers";
import type { AutomationSensor, HouseholdMode } from "./automationEditorModel";

export type ConditionType = AutomationCondition["type"] | "none";
export type ConditionOperator = "equal" | "not_equal" | "greater_than" | "less_than";

interface AutomationConditionFieldsProps {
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
  numericSensors: AutomationSensor[];
  rooms: Room[];
  onConditionTypeChange: (value: ConditionType) => void;
  onConditionCapabilityChange: (value: string) => void;
  onConditionLeftCapabilityChange: (value: string) => void;
  onConditionRightCapabilityChange: (value: string) => void;
  onConditionMarginChange: (value: number) => void;
  onConditionValueChange: (value: number) => void;
  onConditionOperatorChange: (value: ConditionOperator) => void;
  onConditionRoomChange: (value: string) => void;
  onConditionOccupiedChange: (value: boolean) => void;
  onConditionModeChange: (value: HouseholdMode) => void;
  onConditionStartChange: (value: string) => void;
  onConditionEndChange: (value: string) => void;
  onSunOffsetChange: (value: number) => void;
}

function sensorOptions(sensors: AutomationSensor[], includeCapability: boolean) {
  return sensors.map(({ locationName, device, capability }) => (
    <option value={capability.id} key={capability.id}>
      {locationName} · {device.name}{includeCapability ? ` · ${capability.name}` : ""}
    </option>
  ));
}

export default function AutomationConditionFields(props: AutomationConditionFieldsProps) {
  return (
    <div className="rule-line [&_select]:[border:1px_solid_#e1e5ec] [&_select]:[border-radius:10px] [&_select]:[background:#f8f9fc] [&_select]:[padding:10px_12px] [&_select]:[color:#182235] [&_select]:[outline:none] [&_input]:[border:1px_solid_#e1e5ec] [&_input]:[border-radius:10px] [&_input]:[background:#f8f9fc] [&_input]:[padding:10px_12px] [&_input]:[color:#182235] [&_input]:[outline:none] [display:flex] [align-items:center] [gap:10px] [margin-top:14px] [padding:15px] [border-radius:var(--control-radius)] [background:var(--surface-muted)] [&_strong]:[font-size:10px] [&_strong]:[letter-spacing:1px] [&_strong]:[color:#3478f6] [&_strong]:[width:48px] [&_input]:[width:76px] [&.then_strong]:[color:#8d55d8] [[data-theme=dark]_&]:[background:var(--surface-muted)] max-[720px]:[display:grid] max-[720px]:[grid-template-columns:minmax(0,1fr)] max-[720px]:[align-items:stretch] max-[720px]:[&_select]:[width:100%] max-[720px]:[&_select]:[min-width:0] max-[720px]:[&_select]:[max-width:100%] max-[720px]:[&_input]:[width:100%] max-[720px]:[&_input]:[min-width:0] max-[720px]:[&_input]:[max-width:100%] max-[720px]:[&>strong]:[width:auto] max-[720px]:[&>strong]:[padding-top:0] max-[720px]:[&>.rule-stack]:[width:100%] condition">
      <strong>AND</strong>
      <select aria-label="Condition type" value={props.conditionType} onChange={(event) => props.onConditionTypeChange(event.target.value as ConditionType)}>
        <option value="none">no extra condition</option>
        <option value="comparison">a value meets a fixed level</option>
        <option value="capability_comparison">one live value compares with another</option>
        <option value="room_occupancy">a room is occupied</option>
        <option value="time_range">it is within a time range</option>
        <option value="household_mode">the household is home</option>
        <option value="sun_below_horizon">the sun is below the horizon</option>
      </select>
      {props.conditionType === "comparison" && (
        <>
          <select aria-label="Condition capability" value={props.conditionCapability} onChange={(event) => props.onConditionCapabilityChange(event.target.value)}>
            {sensorOptions(props.numericSensors, false)}
          </select>
          <select aria-label="Condition operator" value={props.conditionOperator} onChange={(event) => props.onConditionOperatorChange(event.target.value as ConditionOperator)}>
            <option value="equal">equals</option>
            <option value="not_equal">does not equal</option>
            <option value="greater_than">is above</option>
            <option value="less_than">is below</option>
          </select>
          <input aria-label="Condition value" type="number" value={props.conditionValue} onChange={(event) => props.onConditionValueChange(readNumberInput(event.currentTarget, props.conditionValue))} />
        </>
      )}
      {props.conditionType === "capability_comparison" && (
        <>
          <select aria-label="Left comparison capability" value={props.conditionLeftCapability} onChange={(event) => props.onConditionLeftCapabilityChange(event.target.value)}>
            {sensorOptions(props.numericSensors, true)}
          </select>
          <select aria-label="Condition operator" value={props.conditionOperator} onChange={(event) => props.onConditionOperatorChange(event.target.value as ConditionOperator)}>
            <option value="greater_than">is higher than by at least</option>
            <option value="less_than">is lower than by at least</option>
            <option value="equal">is within</option>
            <option value="not_equal">differs by more than</option>
          </select>
          <select aria-label="Right comparison capability" value={props.conditionRightCapability} onChange={(event) => props.onConditionRightCapabilityChange(event.target.value)}>
            {sensorOptions(props.numericSensors, true)}
          </select>
          <input aria-label="Comparison margin" min="0" step="0.1" type="number" value={props.conditionMargin} onChange={(event) => props.onConditionMarginChange(readNumberInput(event.currentTarget, props.conditionMargin))} />
        </>
      )}
      {props.conditionType === "room_occupancy" && (
        <>
          <select aria-label="Condition room" value={props.conditionRoom} onChange={(event) => props.onConditionRoomChange(event.target.value)}>
            {props.rooms.map((room) => <option value={room.id} key={room.id}>{room.name}</option>)}
          </select>
          <select aria-label="Occupancy state" value={props.conditionOccupied ? "occupied" : "empty"} onChange={(event) => props.onConditionOccupiedChange(event.target.value === "occupied")}>
            <option value="occupied">is occupied</option>
            <option value="empty">is empty</option>
          </select>
        </>
      )}
      {props.conditionType === "time_range" && (
        <>
          <input aria-label="Condition start" type="time" value={props.conditionStart} onChange={(event) => props.onConditionStartChange(event.target.value)} />
          <input aria-label="Condition end" type="time" value={props.conditionEnd} onChange={(event) => props.onConditionEndChange(event.target.value)} />
        </>
      )}
      {props.conditionType === "household_mode" && (
        <select aria-label="Household mode" value={props.conditionMode} onChange={(event) => props.onConditionModeChange(event.target.value as HouseholdMode)}>
          <option value="home">Home</option>
          <option value="away">Away</option>
          <option value="night">Night</option>
          <option value="holiday">Holiday</option>
        </select>
      )}
      {props.conditionType === "sun_below_horizon" && (
        <>
          <input aria-label="Sunset offset" type="number" min="-180" max="180" value={props.sunOffset} onChange={(event) => props.onSunOffsetChange(readNumberInput(event.currentTarget, props.sunOffset))} />
          <span>minutes after sunset</span>
        </>
      )}
    </div>
  );
}
