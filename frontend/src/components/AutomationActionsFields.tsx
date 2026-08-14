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
    <div className="rule-line then">
      <strong>THEN</strong>
      <div className="rule-stack">
        {actions.map((action, index) => (
          <div className="rule-choice" key={index}>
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
              <div className="branch-scenes">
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
                className="rule-remove"
                onClick={() => onRemove(index)}
                aria-label={`Remove action ${index + 1}`}
              >
                <X />
              </button>
            )}
          </div>
        ))}
        <button type="button" className="rule-add" onClick={onAdd}>
          <Plus /> Add action
        </button>
      </div>
    </div>
  );
}
