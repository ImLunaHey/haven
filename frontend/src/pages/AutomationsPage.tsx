import { useState } from "react";
import {
  Check,
  History as HistoryIcon,
  Plus,
  Trash2,
  Workflow,
  X,
} from "lucide-react";
import { api } from "../api";
import type { AppData } from "../appTypes";
import type {
  Automation as AutomationType,
  AutomationInput,
  AutomationRun,
} from "../types";
import Page from "../components/Page";
export default function AutomationsPage({
  data,
  reload,
}: {
  data: AppData;
  reload: () => Promise<void>;
}) {
  const [editing, setEditing] = useState(false);
  const [expanded, setExpanded] = useState<string>();
  const [runs, setRuns] = useState<Record<string, AutomationRun[]>>({});
  const sensors = data.home.rooms.flatMap((r) =>
    r.devices.flatMap((d) =>
      d.capabilities
        .filter((c) => typeof c.value === "number")
        .map((c) => ({ room: r.name, device: d.name, cap: c })),
    ),
  );
  const controls = data.home.rooms.flatMap((r) =>
    r.devices.flatMap((d) =>
      d.capabilities
        .filter((c) => c.writable)
        .map((c) => ({ room: r.name, device: d, cap: c })),
    ),
  );
  const firstSensor = sensors[0],
    firstControl = controls[0];
  const [name, setName] = useState("Comfort automation");
  const [trigger, setTrigger] = useState(firstSensor?.cap.id ?? "");
  const [threshold, setThreshold] = useState(24);
  const [action, setAction] = useState(firstControl?.cap.id ?? "");
  const save = async () => {
    const target = controls.find((c) => c.cap.id === action);
    if (!target) return;
    const input: AutomationInput = {
      name,
      enabled: true,
      trigger_capability_id: trigger,
      above: threshold,
      action: {
        device_id: target.device.id,
        capability_id: target.cap.id,
        value: typeof target.cap.value === "boolean" ? true : 70,
      },
    };
    await api.createAutomation(input);
    setEditing(false);
    await reload();
  };
  const toggle = async (a: AutomationType) => {
    await api.updateAutomation(a.id, {
      name: a.name,
      enabled: !a.enabled,
      trigger_capability_id: a.trigger_capability_id,
      above: a.above,
      below: a.below,
      action: a.action,
    });
    await reload();
  };
  const remove = async (id: string) => {
    await api.deleteAutomation(id);
    await reload();
  };
  const showRuns = async (id: string) => {
    if (expanded === id) return setExpanded(undefined);
    setRuns((current) => ({ ...current, [id]: current[id] ?? [] }));
    setExpanded(id);
    const items = await api.runs(id);
    setRuns((current) => ({ ...current, [id]: items }));
  };
  return (
    <Page title="Automations" sub="Your home, quietly taking care of itself">
      <div className="page-actions">
        <button className="primary" onClick={() => setEditing((v) => !v)}>
          {editing ? <X /> : <Plus />}
          {editing ? "Cancel" : "New automation"}
        </button>
      </div>
      {editing && (
        <section className="panel rule-editor">
          <div className="rule-heading">
            <span>
              <Workflow />
            </span>
            <div>
              <h2>Create an automation</h2>
              <p>Build a rule using the language of your home.</p>
            </div>
          </div>
          <label>
            Name
            <input value={name} onChange={(e) => setName(e.target.value)} />
          </label>
          <div className="rule-line">
            <strong>WHEN</strong>
            <select
              value={trigger}
              onChange={(e) => setTrigger(e.target.value)}
            >
              {sensors.map((s) => (
                <option value={s.cap.id} key={s.cap.id}>
                  {s.room} {s.device.toLowerCase()}
                </option>
              ))}
            </select>
            <span>is above</span>
            <input
              type="number"
              value={threshold}
              onChange={(e) => setThreshold(Number(e.target.value))}
            />
            <span>°</span>
          </div>
          <div className="rule-line then">
            <strong>THEN</strong>
            <span>Set</span>
            <select value={action} onChange={(e) => setAction(e.target.value)}>
              {controls.map((c) => (
                <option value={c.cap.id} key={c.cap.id}>
                  {c.room} {c.device.name} · {c.cap.name}
                </option>
              ))}
            </select>
            <span>on</span>
          </div>
          <button className="primary save-rule" onClick={save}>
            Save automation
          </button>
        </section>
      )}
      <section className="panel automation-list">
        {data.automations.map((a) => (
          <div className="automation-block" key={a.id}>
            <div className="automation-row">
              <span>
                <Workflow />
              </span>
              <div className="automation-copy">
                <b>{a.name}</b>
                <small>
                  {a.enabled ? "Active" : "Paused"} · WHEN a sensor changes →
                  THEN control a device
                </small>
              </div>
              <div className="automation-controls">
                <button onClick={() => api.runAutomation(a.id)}>Run now</button>
                <button
                  className="icon-action"
                  onClick={() => showRuns(a.id)}
                  aria-label={`Recent runs for ${a.name}`}
                >
                  <HistoryIcon />
                </button>
                <button
                  className="icon-action"
                  onClick={() => remove(a.id)}
                  aria-label={`Delete ${a.name}`}
                >
                  <Trash2 />
                </button>
                <button
                  className={a.enabled ? "switch on" : "switch"}
                  onClick={() => toggle(a)}
                  aria-label={`${a.enabled ? "Disable" : "Enable"} ${a.name}`}
                >
                  <i />
                </button>
              </div>
            </div>
            {expanded === a.id && (
              <div className="run-history">
                <strong>RECENT RUNS</strong>
                {runs[a.id]?.length ? (
                  runs[a.id].map((run) => (
                    <div className="run-row" key={run.id}>
                      <span className="run-success">
                        <Check />
                      </span>
                      <div>
                        <b>{run.status}</b>
                        <small>
                          {run.trigger.replaceAll("_", " ")} ·{" "}
                          {run.actions_executed} action
                        </small>
                      </div>
                      <time>
                        {new Date(run.finished_at).toLocaleTimeString([], {
                          hour: "2-digit",
                          minute: "2-digit",
                        })}
                      </time>
                    </div>
                  ))
                ) : (
                  <p>No runs recorded yet. Run this automation to test it.</p>
                )}
              </div>
            )}
          </div>
        ))}
      </section>
    </Page>
  );
}
