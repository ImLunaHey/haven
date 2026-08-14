import { useMemo, useState } from "react";
import { Layers3, Plus, X } from "lucide-react";
import type { AppData } from "../appTypes";
import type { Scene, SceneAction, SceneInput, Value } from "../types";
import { useCreateScene } from "../queries/useCreateScene";
import { useUpdateScene } from "../queries/useUpdateScene";
import { deviceAllowsAutomaticControl } from "../domain";
import { readNumberInput } from "../utils/inputNumbers";

type ActionDraft = {
  draftId: number;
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
      ? scene.actions.map((action, draftId) => ({
          draftId,
          capabilityId: action.capability_id,
          value: action.value,
        }))
      : controls[0]
        ? [{ draftId: 0, capabilityId: controls[0].capability.id, value: controls[0].capability.value }]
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
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] scene-editor [[data-theme=dark]_&_input]:[color:var(--text)] [[data-theme=dark]_&_input]:[border-color:#292a2f] [[data-theme=dark]_&_input]:[background:var(--surface)] [[data-theme=dark]_&_select]:[color:var(--text)] [[data-theme=dark]_&_select]:[border-color:#292a2f] [[data-theme=dark]_&_select]:[background:var(--surface)] [margin-bottom:18px] [padding:16px_18px] [&_label]:[display:grid] [&_label]:[gap:7px] [&_label]:[color:var(--text-muted)] [&_label]:[font-size:11px] [&_label]:[font-weight:700] [&_input]:[min-width:0] [&_input]:[border:1px_solid_#e1e5ec] [&_input]:[border-radius:var(--control-radius)] [&_input]:[background:var(--surface-muted)] [&_input]:[padding:10px_12px] [&_input]:[color:var(--text)] [&_input]:[outline:none] [&_select]:[min-width:0] [&_select]:[border:1px_solid_#e1e5ec] [&_select]:[border-radius:var(--control-radius)] [&_select]:[background:var(--surface-muted)] [&_select]:[padding:10px_12px] [&_select]:[color:var(--text)] [&_select]:[outline:none] max-[720px]:[padding:13px] max-[720px]:[overflow:hidden] [&_input]:[border-color:var(--separator)] [&_select]:[border-color:var(--separator)]">
      <div className="rule-heading [display:flex] [gap:13px] [align-items:center] [margin-bottom:22px] [&>span]:[display:grid] [&>span]:[place-items:center] [&>span]:[width:43px] [&>span]:[height:43px] [&>span]:[border-radius:13px] [&>span]:[background:#eaf1ff] [&>span]:[color:#3478f6] [&_h2]:[margin:0] [&_h2]:[font-size:17px] [&_p]:[margin:3px_0_0] [&_p]:[color:#8792a3] [&_p]:[font-size:12px] [&>button]:[margin-left:auto] [&>button]:[flex:0_0_auto] [&>button]:[display:grid] [&>button]:[place-items:center] [&>button]:[width:36px] [&>button]:[height:36px] [&>button]:[padding:0] [[data-theme=dark]_&>span]:[color:#79a8ff] [[data-theme=dark]_&>span]:[background:#292a2f] max-[720px]:[&>div]:[min-width:0]">
        <span><Layers3 /></span>
        <div>
          <h2>{scene ? "Edit scene" : "Create a scene"}</h2>
          <p>Choose the state Haven should coordinate across your home.</p>
        </div>
        <button className="icon-action [&_svg]:[width:16px] [display:grid] [place-items:center]" onClick={onClose} aria-label="Close scene editor">
          <X />
        </button>
      </div>
      <div className="scene-editor-fields [display:grid] [grid-template-columns:1fr_180px] [gap:12px] max-[720px]:[grid-template-columns:minmax(0,1fr)]">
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
      <div className="scene-editor-actions [display:grid] [gap:7px] [color:var(--text-muted)] [font-size:11px] [font-weight:700] [margin-top:18px]">
        <strong>COORDINATED ACTIONS</strong>
        {actions.map((action, index) => {
          const selected = controls.find(
            ({ capability }) => capability.id === action.capabilityId,
          );
          return (
            <div className="scene-action-editor [display:grid] [grid-template-columns:minmax(0,1fr)_minmax(90px,160px)_auto] [gap:8px] [align-items:center] max-[720px]:[grid-template-columns:minmax(0,1fr)] max-[720px]:[&_.rule-remove]:[justify-self:end]" key={action.draftId}>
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
                  className="rule-remove [display:inline-flex] [align-items:center] [justify-content:center] [gap:5px] [border:0] [color:#a36a70] [background:#f5e9ea] [font-size:10px] [&_svg]:[width:13px] [flex:0_0_28px] [width:28px] [height:28px] [border-radius:8px] [[data-theme=dark]_&]:[color:#e0979d] [[data-theme=dark]_&]:[background:#3a282b]"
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
          className="rule-add [display:inline-flex] [align-items:center] [justify-content:center] [gap:5px] [border:0] [color:var(--accent)] [background:none] [font-size:10px] [justify-self:start] [padding:7px_2px] [&.standalone]:[margin:9px_0_0_63px] [&_svg]:[width:13px] max-[720px]:[&.standalone]:[margin-left:0]"
          disabled={!controls.length}
          onClick={() => controls[0] && setActions((current) => [...current, { draftId: Date.now(), capabilityId: controls[0].capability.id, value: controls[0].capability.value }])}
        >
          <Plus /> Add device state
        </button>
      </div>
      {(create.error || update.error) && <p role="alert">Haven couldn’t save this scene. Check each device state and try again.</p>}
      <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600] save-rule [display:flex] [align-items:center] [gap:7px] [margin:18px_0_0_auto] [min-height:34px] [border:1px_solid_#0062db] [border-radius:var(--control-radius)] [background:var(--accent)] [font-size:11px] [font-weight:600]" disabled={saving || !name.trim() || !actions.length} onClick={save}>
        {saving ? "Saving…" : "Save scene"}
      </button>
    </section>
  );
}
