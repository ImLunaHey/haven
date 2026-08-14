import type { AutomationExecutionMode, AutomationTrigger } from "../types";
import { readFiniteNumber, readNumberInput } from "../utils/inputNumbers";

interface AutomationReliabilityFieldsProps {
  triggerType: AutomationTrigger["type"];
  forSeconds: number;
  hysteresis: number;
  executionMode: AutomationExecutionMode;
  maxRuntimeSeconds: number;
  retryAttempts: number;
  retryDelaySeconds: number;
  onForSecondsChange: (value: number) => void;
  onHysteresisChange: (value: number) => void;
  onExecutionModeChange: (value: AutomationExecutionMode) => void;
  onMaxRuntimeSecondsChange: (value: number) => void;
  onRetryAttemptsChange: (value: number) => void;
  onRetryDelaySecondsChange: (value: number) => void;
}

export default function AutomationReliabilityFields(props: AutomationReliabilityFieldsProps) {
  return (
    <div className="rule-line [&_select]:[border:1px_solid_#e1e5ec] [&_select]:[border-radius:10px] [&_select]:[background:#f8f9fc] [&_select]:[padding:10px_12px] [&_select]:[color:#182235] [&_select]:[outline:none] [&_input]:[border:1px_solid_#e1e5ec] [&_input]:[border-radius:10px] [&_input]:[background:#f8f9fc] [&_input]:[padding:10px_12px] [&_input]:[color:#182235] [&_input]:[outline:none] [display:flex] [align-items:center] [gap:10px] [margin-top:14px] [padding:15px] [border-radius:var(--control-radius)] [background:var(--surface-muted)] [&_strong]:[font-size:10px] [&_strong]:[letter-spacing:1px] [&_strong]:[color:#3478f6] [&_strong]:[width:48px] [&_input]:[width:76px] [&.then_strong]:[color:#8d55d8] [[data-theme=dark]_&]:[background:var(--surface-muted)] max-[720px]:[display:grid] max-[720px]:[grid-template-columns:minmax(0,1fr)] max-[720px]:[align-items:stretch] max-[720px]:[&_select]:[width:100%] max-[720px]:[&_select]:[min-width:0] max-[720px]:[&_select]:[max-width:100%] max-[720px]:[&_input]:[width:100%] max-[720px]:[&_input]:[min-width:0] max-[720px]:[&_input]:[max-width:100%] max-[720px]:[&>strong]:[width:auto] max-[720px]:[&>strong]:[padding-top:0] max-[720px]:[&>.rule-stack]:[width:100%] reliability">
      <strong>BEHAVIOUR</strong>
      <div className="reliability-grid [display:grid] [flex:1] [grid-template-columns:repeat(3,minmax(0,1fr))] [gap:12px] [min-width:0] [&_label]:[display:grid] [&_label]:[gap:6px] [&_label]:[color:var(--text-muted)] [&_label]:[font-size:10px] [&_label]:[font-weight:600] [&_label>span]:[display:flex] [&_label>span]:[align-items:center] [&_label>span]:[gap:7px] [&_input]:[width:84px] [&_select]:[width:100%] max-[720px]:[grid-template-columns:minmax(0,1fr)] max-[720px]:[&_input]:[flex:0_0_92px] max-[720px]:[&_input]:[width:92px]">
        {(props.triggerType.startsWith("numeric") || props.triggerType.startsWith("boolean")) && (
          <label>
            Confirm for
            <span><input aria-label="Trigger confirmation seconds" type="number" min="0" max="86400" value={props.forSeconds} onChange={(event) => props.onForSecondsChange(readNumberInput(event.currentTarget, props.forSeconds))} /> seconds</span>
          </label>
        )}
        {props.triggerType.startsWith("numeric") && (
          <label>
            Reset margin
            <span><input aria-label="Trigger hysteresis" type="number" min="0" step="0.1" value={props.hysteresis} onChange={(event) => props.onHysteresisChange(readNumberInput(event.currentTarget, props.hysteresis))} /> from threshold</span>
          </label>
        )}
        <label>
          If already running
          <select aria-label="Execution mode" value={props.executionMode} onChange={(event) => props.onExecutionModeChange(event.target.value as AutomationExecutionMode)}>
            <option value="single">Ignore the new trigger</option>
            <option value="restart">Restart with the latest trigger</option>
            <option value="queued">Queue every trigger</option>
          </select>
        </label>
        <label>
          Stop after
          <span><input aria-label="Maximum runtime seconds" type="number" min="1" max="86400" value={props.maxRuntimeSeconds} onChange={(event) => props.onMaxRuntimeSecondsChange(readNumberInput(event.currentTarget, props.maxRuntimeSeconds))} /> seconds</span>
        </label>
        <label>
          Retry failed actions
          <select aria-label="Retry attempts" value={props.retryAttempts} onChange={(event) => props.onRetryAttemptsChange(readFiniteNumber(event.currentTarget.value, props.retryAttempts))}>
            <option value={0}>Never</option>
            <option value={1}>Once</option>
            <option value={2}>Twice</option>
            <option value={3}>Three times</option>
          </select>
        </label>
        {props.retryAttempts > 0 && (
          <label>
            Wait between retries
            <span><input aria-label="Retry delay seconds" type="number" min="0" max="3600" value={props.retryDelaySeconds} onChange={(event) => props.onRetryDelaySecondsChange(readNumberInput(event.currentTarget, props.retryDelaySeconds))} /> seconds</span>
          </label>
        )}
      </div>
    </div>
  );
}
