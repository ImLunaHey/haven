import { Plus, X } from "lucide-react";
import type { AutomationAction, MediaControlAction, MediaSession, Scene } from "../types";
import { readNumberInput } from "../utils/inputNumbers";
import {
  initialControlValue,
  type AutomationActionDraft,
  type AutomationSensor,
} from "./automationEditorModel";
import ActionCapabilityValueField from "./ActionCapabilityValueField";

interface AutomationActionsFieldsProps {
  actions: AutomationActionDraft[];
  controls: AutomationSensor[];
  numericSensors: AutomationSensor[];
  scenes: Scene[];
  mediaSessions: MediaSession[];
  speechDevices: Array<{ id: string; name: string; roomName: string }>;
  speechLanguages: string[];
  onAdd: () => void;
  onRemove: (index: number) => void;
  onUpdate: (index: number, patch: Partial<AutomationActionDraft>) => void;
}

export default function AutomationActionsFields({
  actions,
  controls,
  numericSensors,
  scenes,
  mediaSessions,
  speechDevices,
  speechLanguages,
  onAdd,
  onRemove,
  onUpdate,
}: AutomationActionsFieldsProps) {
  return (
    <div className="rule-line [&_select]:[border:1px_solid_#e1e5ec] [&_select]:[border-radius:10px] [&_select]:[background:#f8f9fc] [&_select]:[padding:10px_12px] [&_select]:[color:#182235] [&_select]:[outline:none] [&_input]:[border:1px_solid_#e1e5ec] [&_input]:[border-radius:10px] [&_input]:[background:#f8f9fc] [&_input]:[padding:10px_12px] [&_input]:[color:#182235] [&_input]:[outline:none] [display:flex] [align-items:center] [gap:10px] [margin-top:14px] [padding:15px] [border-radius:var(--control-radius)] [background:var(--surface-muted)] [&_strong]:[font-size:10px] [&_strong]:[letter-spacing:1px] [&_strong]:[color:#3478f6] [&_strong]:[width:48px] [&_input]:[width:76px] [&.then_strong]:[color:#8d55d8] [[data-theme=dark]_&]:[background:var(--surface-muted)] max-[720px]:[display:grid] max-[720px]:[grid-template-columns:minmax(0,1fr)] max-[720px]:[align-items:stretch] max-[720px]:[&_select]:[width:100%] max-[720px]:[&_select]:[min-width:0] max-[720px]:[&_select]:[max-width:100%] max-[720px]:[&_input]:[width:100%] max-[720px]:[&_input]:[min-width:0] max-[720px]:[&_input]:[max-width:100%] max-[720px]:[&>strong]:[width:auto] max-[720px]:[&>strong]:[padding-top:0] max-[720px]:[&>.rule-stack]:[width:100%] then">
      <strong>THEN</strong>
      <div className="rule-stack [display:grid] [flex:1] [gap:8px]">
        {actions.map((action, index) => (
          <div className="rule-choice [display:flex] [align-items:center] [gap:8px] [min-width:0] [&_select]:[flex:1] [&_select]:[min-width:0] [&_span]:[color:var(--text-muted)] [&_span]:[font-size:10px] max-[720px]:[flex-wrap:wrap] max-[720px]:[&>select]:[flex:1_1_100%] max-[720px]:[&>select]:[width:100%] max-[720px]:[&>input]:[flex:1_1_100%] max-[720px]:[&>input]:[width:100%] max-[720px]:[width:100%]" key={action.draftId}>
            <select
              value={action.type}
              onChange={(event) =>
                onUpdate(index, { type: event.target.value as AutomationAction["type"] })
              }
              aria-label={`Action ${index + 1} type`}
            >
              <option value="set_capability">set a device</option>
              <option value="activate_scene">activate a scene</option>
              <option value="activate_scene_with_restore">activate a scene and remember the room</option>
              <option value="restore_scene">restore the remembered room</option>
              <option value="control_media">control media playback</option>
              <option value="speak_announcement">speak an announcement</option>
              <option value="create_notification">send a notification</option>
              <option value="delay">wait</option>
              <option value="wait_until">wait until a condition is true</option>
              <option value="choose">choose a scene from a condition</option>
              <option value="log_event">record an activity</option>
            </select>
            {action.type === "set_capability" && (
              <select
                aria-label={`Action ${index + 1} capability`}
                value={action.capabilityId}
                onChange={(event) => {
                  const selected = controls.find(
                    ({ capability }) => capability.id === event.target.value,
                  );
                  onUpdate(index, {
                    capabilityId: event.target.value,
                    value: initialControlValue(selected?.capability),
                  });
                }}
              >
                {controls.map(({ locationName, device, capability }) => (
                  <option value={capability.id} key={capability.id}>
                    {locationName} · {device.name} · {capability.name}
                  </option>
                ))}
              </select>
            )}
            {action.type === "set_capability" && (() => {
              const control = controls.find(
                ({ capability }) => capability.id === action.capabilityId,
              );
              return control ? (
                <ActionCapabilityValueField
                  actionIndex={index}
                  control={control}
                  value={action.value}
                  onChange={(value) => onUpdate(index, { value })}
                />
              ) : null;
            })()}
            {(action.type === "activate_scene" ||
              action.type === "activate_scene_with_restore") && (
              <select
                aria-label={`Action ${index + 1} scene`}
                value={action.sceneId}
                onChange={(event) => onUpdate(index, { sceneId: event.target.value })}
              >
                {scenes.map((scene) => (
                  <option value={scene.id} key={scene.id}>{scene.name}</option>
                ))}
              </select>
            )}
            {(action.type === "activate_scene_with_restore" || action.type === "restore_scene") && (
              <input
                aria-label={`Action ${index + 1} restore key`}
                value={action.restoreKey}
                onChange={(event) => onUpdate(index, { restoreKey: event.target.value })}
                placeholder="media_lounge"
              />
            )}
            {action.type === "control_media" && (
              <>
                <select
                  aria-label={`Action ${index + 1} media player`}
                  value={action.mediaDevice}
                  onChange={(event) => onUpdate(index, { mediaDevice: event.target.value })}
                >
                  <option value="">Any active player</option>
                  {mediaSessions.map((session) => (
                    <option value={session.device_name} key={session.id}>{session.device_name}</option>
                  ))}
                </select>
                <select
                  aria-label={`Action ${index + 1} media command`}
                  value={action.mediaCommand}
                  onChange={(event) =>
                    onUpdate(index, {
                      mediaCommand: event.target.value as MediaControlAction,
                    })
                  }
                >
                  <option value="pause">Pause</option>
                  <option value="resume">Resume</option>
                  <option value="stop">Stop</option>
                </select>
              </>
            )}
            {action.type === "speak_announcement" && (
              <>
                <select
                  aria-label={`Action ${index + 1} speech device`}
                  value={action.speechDeviceId}
                  onChange={(event) => onUpdate(index, { speechDeviceId: event.target.value })}
                >
                  {speechDevices.map((device) => (
                    <option value={device.id} key={device.id}>{device.roomName} · {device.name}</option>
                  ))}
                </select>
                <select
                  aria-label={`Action ${index + 1} speech language`}
                  value={action.speechLanguage}
                  onChange={(event) => onUpdate(index, { speechLanguage: event.target.value })}
                >
                  {speechLanguages.map((language) => <option value={language} key={language}>{language}</option>)}
                </select>
                <label className="inline-check"><input checked={action.speechSlow} onChange={(event) => onUpdate(index, { speechSlow: event.target.checked })} type="checkbox" />Speak slowly</label>
              </>
            )}
            {action.type === "create_notification" && (
              <>
                <input
                  aria-label={`Action ${index + 1} notification title`}
                  maxLength={80}
                  placeholder="Default Haven title"
                  value={action.notificationTitle}
                  onChange={(event) => onUpdate(index, { notificationTitle: event.target.value })}
                />
                <select
                  aria-label={`Action ${index + 1} notification priority`}
                  value={action.notificationPriority}
                  onChange={(event) => onUpdate(index, { notificationPriority: event.target.value as AutomationActionDraft["notificationPriority"] })}
                >
                  <option value="automatic">Automatic from alert content</option>
                  <option value="low">Low</option>
                  <option value="normal">Normal</option>
                  <option value="high">High</option>
                  <option value="critical">Critical</option>
                </select>
              </>
            )}
            {(action.type === "create_notification" || action.type === "log_event" || action.type === "speak_announcement") && (
              <input
                aria-label={`Action ${index + 1} message`}
                maxLength={action.type === "speak_announcement" ? 1000 : undefined}
                value={action.message}
                onChange={(event) => onUpdate(index, { message: event.target.value })}
              />
            )}
            {action.type === "delay" && (
              <>
                <input
                  aria-label={`Action ${index + 1} delay`}
                  type="number"
                  min="0"
                  value={action.seconds}
                  onChange={(event) =>
                    onUpdate(index, {
                      seconds: readNumberInput(event.currentTarget, action.seconds),
                    })
                  }
                />
                <span>seconds</span>
              </>
            )}
            {(action.type === "wait_until" || action.type === "choose") && (
              <>
                <select
                  aria-label={`Action ${index + 1} condition capability`}
                  value={action.conditionCapabilityId}
                  onChange={(event) =>
                    onUpdate(index, { conditionCapabilityId: event.target.value })
                  }
                >
                  {numericSensors.map(({ locationName, device, capability }) => (
                    <option value={capability.id} key={capability.id}>
                      {locationName} · {device.name} · {capability.name}
                    </option>
                  ))}
                </select>
                <select
                  aria-label={`Action ${index + 1} condition operator`}
                  value={action.conditionOperator}
                  onChange={(event) =>
                    onUpdate(index, {
                      conditionOperator: event.target.value as AutomationActionDraft["conditionOperator"],
                    })
                  }
                >
                  <option value="equal">equals</option>
                  <option value="not_equal">does not equal</option>
                  <option value="greater_than">is above</option>
                  <option value="less_than">is below</option>
                </select>
                <input
                  aria-label={`Action ${index + 1} condition value`}
                  type="number"
                  value={action.conditionValue}
                  onChange={(event) =>
                    onUpdate(index, {
                      conditionValue: readNumberInput(
                        event.currentTarget,
                        action.conditionValue,
                      ),
                    })
                  }
                />
              </>
            )}
            {action.type === "wait_until" && (
              <>
                <input
                  aria-label={`Action ${index + 1} timeout`}
                  type="number"
                  min="1"
                  max="86400"
                  value={action.timeoutSeconds}
                  onChange={(event) =>
                    onUpdate(index, {
                      timeoutSeconds: readNumberInput(
                        event.currentTarget,
                        action.timeoutSeconds,
                      ),
                    })
                  }
                />
                <span>second timeout</span>
              </>
            )}
            {action.type === "choose" && (
              <div className="branch-scenes [&_label]:[display:grid] [&_label]:[gap:6px] [&_label]:[color:var(--text-muted)] [&_label]:[font-size:10px] [&_label]:[font-weight:600] [display:grid] [flex:1_1_100%] [grid-template-columns:repeat(2,minmax(0,1fr))] [gap:8px] [width:100%] max-[720px]:[grid-template-columns:minmax(0,1fr)]">
                <label>
                  If true
                  <select
                    aria-label={`Action ${index + 1} then scene`}
                    value={action.thenSceneId}
                    onChange={(event) => onUpdate(index, { thenSceneId: event.target.value })}
                  >
                    {scenes.map((scene) => (
                      <option value={scene.id} key={scene.id}>{scene.name}</option>
                    ))}
                  </select>
                </label>
                <label>
                  Otherwise
                  <select
                    aria-label={`Action ${index + 1} else scene`}
                    value={action.elseSceneId}
                    onChange={(event) => onUpdate(index, { elseSceneId: event.target.value })}
                  >
                    <option value="">Do nothing</option>
                    {scenes.map((scene) => (
                      <option value={scene.id} key={scene.id}>{scene.name}</option>
                    ))}
                  </select>
                </label>
              </div>
            )}
            {actions.length > 1 && (
              <button
                type="button"
                className="rule-remove [display:inline-flex] [align-items:center] [justify-content:center] [gap:5px] [border:0] [color:#a36a70] [background:#f5e9ea] [font-size:10px] [&_svg]:[width:13px] [flex:0_0_28px] [width:28px] [height:28px] [border-radius:8px] [[data-theme=dark]_&]:[color:#e0979d] [[data-theme=dark]_&]:[background:#3a282b]"
                onClick={() => onRemove(index)}
                aria-label={`Remove action ${index + 1}`}
              >
                <X />
              </button>
            )}
          </div>
        ))}
        <button type="button" className="rule-add [display:inline-flex] [align-items:center] [justify-content:center] [gap:5px] [border:0] [color:var(--accent)] [background:none] [font-size:10px] [justify-self:start] [padding:7px_2px] [&.standalone]:[margin:9px_0_0_63px] [&_svg]:[width:13px] max-[720px]:[&.standalone]:[margin-left:0]" onClick={onAdd}>
          <Plus /> Add action
        </button>
      </div>
    </div>
  );
}
