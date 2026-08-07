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
import { useTranslation } from "react-i18next";
import { useQuery } from "@tanstack/react-query";
import ScheduleList from "../components/ScheduleList";
export default function AutomationsPage({
  data,
  reload,
}: {
  data: AppData;
  reload: () => Promise<void>;
}) {
  const { t } = useTranslation();
  const { data: schedules = [], isLoading: schedulesLoading } = useQuery({
    queryKey: ["schedules"],
    queryFn: api.schedules,
    refetchInterval: 15_000,
  });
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
  const [actions, setActions] = useState([firstControl?.cap.id ?? ""]);
  const [conditionEnabled, setConditionEnabled] = useState(false);
  const [conditionCapability, setConditionCapability] = useState(
    firstSensor?.cap.id ?? "",
  );
  const [conditionOperator, setConditionOperator] = useState<
    "greater_than" | "less_than"
  >("greater_than");
  const [conditionValue, setConditionValue] = useState(20);
  const save = async () => {
    const target = controls.find((c) => c.cap.id === actions[0]);
    if (!target) return;
    const mappedActions = actions
      .map((id) => controls.find((control) => control.cap.id === id))
      .filter((control) => control !== undefined)
      .map((control) => ({
        device_id: control.device.id,
        capability_id: control.cap.id,
        value: typeof control.cap.value === "boolean" ? true : 70,
      }));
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
      actions: mappedActions,
      conditions: conditionEnabled
        ? [
            {
              capability_id: conditionCapability,
              operator: conditionOperator,
              value: conditionValue,
            },
          ]
        : [],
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
      conditions: a.conditions ?? [],
      actions: a.actions ?? [],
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
    <Page title={t("automation.title")} sub={t("automation.subtitle")}>
      <div className="page-actions">
        <button className="primary" onClick={() => setEditing((v) => !v)}>
          {editing ? <X /> : <Plus />}
          {editing ? t("automation.cancel") : t("automation.new")}
        </button>
      </div>
      {editing && (
        <section className="panel rule-editor">
          <div className="rule-heading">
            <span>
              <Workflow />
            </span>
            <div>
              <h2>{t("automation.create")}</h2>
              <p>{t("automation.createHelp")}</p>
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
            <div className="rule-stack">
              {actions.map((selected, index) => (
                <div className="rule-choice" key={index}>
                  <span>{index ? "AND" : "Set"}</span>
                  <select
                    value={selected}
                    onChange={(event) =>
                      setActions((current) =>
                        current.map((value, item) =>
                          item === index ? event.target.value : value,
                        ),
                      )
                    }
                  >
                    {controls.map((control) => (
                      <option value={control.cap.id} key={control.cap.id}>
                        {control.room} {control.device.name} · {control.cap.name}
                      </option>
                    ))}
                  </select>
                  {index > 0 && (
                    <button
                      className="rule-remove"
                      onClick={() =>
                        setActions((current) =>
                          current.filter((_, item) => item !== index),
                        )
                      }
                      aria-label={`Remove action ${index + 1}`}
                    >
                      <X />
                    </button>
                  )}
                </div>
              ))}
              <button
                className="rule-add"
                onClick={() =>
                  setActions((current) => [
                    ...current,
                    firstControl?.cap.id ?? "",
                  ])
                }
              >
                <Plus /> Add action
              </button>
            </div>
          </div>
          {conditionEnabled ? (
            <div className="rule-line condition">
              <strong>AND</strong>
              <div className="rule-choice">
                <select
                  value={conditionCapability}
                  onChange={(event) =>
                    setConditionCapability(event.target.value)
                  }
                >
                  {sensors.map((sensor) => (
                    <option value={sensor.cap.id} key={sensor.cap.id}>
                      {sensor.room} {sensor.device.toLowerCase()}
                    </option>
                  ))}
                </select>
                <select
                  value={conditionOperator}
                  onChange={(event) =>
                    setConditionOperator(
                      event.target.value as "greater_than" | "less_than",
                    )
                  }
                >
                  <option value="greater_than">is above</option>
                  <option value="less_than">is below</option>
                </select>
                <input
                  type="number"
                  value={conditionValue}
                  onChange={(event) =>
                    setConditionValue(Number(event.target.value))
                  }
                />
                <button
                  className="rule-remove"
                  onClick={() => setConditionEnabled(false)}
                  aria-label="Remove condition"
                >
                  <X />
                </button>
              </div>
            </div>
          ) : (
            <button
              className="rule-add standalone"
              onClick={() => setConditionEnabled(true)}
            >
              <Plus /> Add condition
            </button>
          )}
          <button className="primary save-rule" onClick={save}>
            {t("automation.save")}
          </button>
        </section>
      )}
      <section className="panel schedule-panel">
        <div className="schedule-heading">
          <div>
            <h2>Scheduled routines</h2>
            <p>Loaded live from your Haven configuration.</p>
          </div>
          <span>{schedules.filter((schedule) => schedule.enabled).length} active</span>
        </div>
        <ScheduleList schedules={schedules} loading={schedulesLoading} />
      </section>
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
                  {a.enabled ? t("automation.active") : t("automation.paused")} · WHEN a sensor changes →
                  THEN control a device
                </small>
              </div>
              <div className="automation-controls">
                <button onClick={() => api.runAutomation(a.id)}>{t("automation.runNow")}</button>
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
