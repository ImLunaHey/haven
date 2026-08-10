import type { AutomationExecutionMode, AutomationTrigger } from "../types";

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
    <div className="rule-line reliability">
      <strong>BEHAVIOUR</strong>
      <div className="reliability-grid">
        {(props.triggerType.startsWith("numeric") || props.triggerType.startsWith("boolean")) && (
          <label>
            Confirm for
            <span><input aria-label="Trigger confirmation seconds" type="number" min="0" max="86400" value={props.forSeconds} onChange={(event) => props.onForSecondsChange(Number(event.target.value))} /> seconds</span>
          </label>
        )}
        {props.triggerType.startsWith("numeric") && (
          <label>
            Reset margin
            <span><input aria-label="Trigger hysteresis" type="number" min="0" step="0.1" value={props.hysteresis} onChange={(event) => props.onHysteresisChange(Number(event.target.value))} /> from threshold</span>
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
          <span><input aria-label="Maximum runtime seconds" type="number" min="1" max="86400" value={props.maxRuntimeSeconds} onChange={(event) => props.onMaxRuntimeSecondsChange(Number(event.target.value))} /> seconds</span>
        </label>
        <label>
          Retry failed actions
          <select aria-label="Retry attempts" value={props.retryAttempts} onChange={(event) => props.onRetryAttemptsChange(Number(event.target.value))}>
            <option value={0}>Never</option>
            <option value={1}>Once</option>
            <option value={2}>Twice</option>
            <option value={3}>Three times</option>
          </select>
        </label>
        {props.retryAttempts > 0 && (
          <label>
            Wait between retries
            <span><input aria-label="Retry delay seconds" type="number" min="0" max="3600" value={props.retryDelaySeconds} onChange={(event) => props.onRetryDelaySecondsChange(Number(event.target.value))} /> seconds</span>
          </label>
        )}
      </div>
    </div>
  );
}
