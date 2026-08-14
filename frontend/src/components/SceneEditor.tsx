import { useMemo, useState } from "react";
import { Layers3, Plus, X } from "lucide-react";
import type { AppData } from "../appTypes";
import type { Scene, SceneAction, SceneInput, Value } from "../types";
import { useCreateScene } from "../queries/useCreateScene";
import { useUpdateScene } from "../queries/useUpdateScene";
import { deviceAllowsAutomaticControl } from "../domain";
import { readNumberInput } from "../utils/inputNumbers";

type ActionDraft = {
  capabilityId: string;
  value: Value;
};

export default function SceneEditor({
  data,
  scene,
  onClose,
}: {
  data: AppData;
  scene?: Scene;
  onClose: () => void;
}) {
  const create = useCreateScene();
  const update = useUpdateScene();
  const controls = useMemo(
    () =>
      data.home.rooms.flatMap((room) =>
        room.devices.flatMap((device) =>
          deviceAllowsAutomaticControl(device) ? device.capabilities
            .filter((capability) => capability.writable)
            .map((capability) => ({ room, device, capability })) : [],
        ),
      ),
    [data.home.rooms],
  );
  const [name, setName] = useState(scene?.name ?? "Evening calm");
  const [icon, setIcon] = useState(scene?.icon ?? "sparkles");
  const [actions, setActions] = useState<ActionDraft[]>(
    scene?.actions.length
      ? scene.actions.map((action) => ({
          capabilityId: action.capability_id,
          value: action.value,
        }))
      : controls[0]
        ? [{ capabilityId: controls[0].capability.id, value: controls[0].capability.value }]
        : [],
  );

  const updateAction = (index: number, patch: Partial<ActionDraft>) =>
    setActions((current) =>
      current.map((action, actionIndex) =>
        actionIndex === index ? { ...action, ...patch } : action,
      ),
    );

  const save = async () => {
    const input: SceneInput = {
      name,
      icon,
      actions: actions.flatMap<SceneAction>((action) => {
        const control = controls.find(
          ({ capability }) => capability.id === action.capabilityId,
        );
        return control
          ? [
              {
                device_id: control.device.id,
                capability_id: control.capability.id,
                value: action.value,
              },
            ]
          : [];
      }),
    };
    if (scene) await update.mutateAsync({ id: scene.id, input });
    else await create.mutateAsync(input);
    onClose();
  };
  const saving = create.isPending || update.isPending;

  return (
    <section className="panel scene-editor">
      <div className="rule-heading">
        <span><Layers3 /></span>
        <div>
          <h2>{scene ? "Edit scene" : "Create a scene"}</h2>
          <p>Choose the state Haven should coordinate across your home.</p>
        </div>
        <button className="icon-action" onClick={onClose} aria-label="Close scene editor">
          <X />
        </button>
      </div>
      <div className="scene-editor-fields">
        <label>
          Name
          <input aria-label="Scene name" value={name} onChange={(event) => setName(event.target.value)} />
        </label>
        <label>
          Character
          <select aria-label="Scene icon" value={icon} onChange={(event) => setIcon(event.target.value)}>
            <option value="sparkles">Calm</option>
            <option value="sun">Morning</option>
            <option value="film">Movie</option>
            <option value="house">Away</option>
            <option value="moon">Night</option>
          </select>
        </label>
      </div>
      <div className="scene-editor-actions">
        <strong>COORDINATED ACTIONS</strong>
        {actions.map((action, index) => {
          const selected = controls.find(
            ({ capability }) => capability.id === action.capabilityId,
          );
          return (
            <div className="scene-action-editor" key={`${index}-${action.capabilityId}`}>
              <select
                aria-label={`Scene action ${index + 1} device`}
                value={action.capabilityId}
                onChange={(event) => {
                  const control = controls.find(
                    ({ capability }) => capability.id === event.target.value,
                  );
                  if (control)
                    updateAction(index, {
                      capabilityId: control.capability.id,
                      value: control.capability.value,
                    });
                }}
              >
                {controls.map(({ room, device, capability }) => (
                  <option value={capability.id} key={capability.id}>
                    {room.name} · {device.name} · {capability.name}
                  </option>
                ))}
              </select>
              {typeof selected?.capability.value === "boolean" ? (
                <select
                  aria-label={`Scene action ${index + 1} value`}
                  value={action.value === true ? "on" : "off"}
                  onChange={(event) => updateAction(index, { value: event.target.value === "on" })}
                >
                  <option value="on">On</option>
                  <option value="off">Off</option>
                </select>
              ) : selected?.capability.options.length ? (
                <select
                  aria-label={`Scene action ${index + 1} value`}
                  value={String(action.value)}
                  onChange={(event) => updateAction(index, { value: event.target.value })}
                >
                  {selected.capability.options.map((option) => <option value={option} key={option}>{option}</option>)}
                </select>
              ) : typeof selected?.capability.value === "number" ? (
                <input
                  aria-label={`Scene action ${index + 1} value`}
                  type="number"
                  value={typeof action.value === "number" ? action.value : selected.capability.value}
                  onChange={(event) => updateAction(index, { value: readNumberInput(event.currentTarget, selected.capability.value as number) })}
                />
              ) : (
                <input
                  aria-label={`Scene action ${index + 1} value`}
                  value={String(action.value)}
                  onChange={(event) => updateAction(index, { value: event.target.value })}
                />
              )}
              {actions.length > 1 && (
                <button
                  className="rule-remove"
                  onClick={() => setActions((current) => current.filter((_, actionIndex) => actionIndex !== index))}
                  aria-label={`Remove scene action ${index + 1}`}
                >
                  <X />
                </button>
              )}
            </div>
          );
        })}
        <button
          className="rule-add"
          disabled={!controls.length}
          onClick={() => controls[0] && setActions((current) => [...current, { capabilityId: controls[0].capability.id, value: controls[0].capability.value }])}
        >
          <Plus /> Add device state
        </button>
      </div>
      {(create.error || update.error) && <p role="alert">Haven couldn’t save this scene. Check each device state and try again.</p>}
      <button className="primary save-rule" disabled={saving || !name.trim() || !actions.length} onClick={save}>
        {saving ? "Saving…" : "Save scene"}
      </button>
    </section>
  );
}
