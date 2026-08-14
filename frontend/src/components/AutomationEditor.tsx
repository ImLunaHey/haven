import { useMemo, useState } from "react";
import { useForm, useStore } from "@tanstack/react-form";
import { Workflow, X } from "lucide-react";
import type { AppData } from "../appTypes";
import type { Automation, AutomationTrigger, MediaSession } from "../types";
import { useCreateAutomation } from "../queries/useCreateAutomation";
import { useUpdateAutomation } from "../queries/useUpdateAutomation";
import { useCamerasQuery } from "../queries/useCamerasQuery";
import { useMediaQuery } from "../queries/useMediaQuery";
import { useGoogleTtsQuery } from "../queries/useGoogleTtsQuery";
import { deviceAllowsAutomaticControl } from "../domain";
import AutomationActionsFields from "./AutomationActionsFields";
import AutomationConditionFields from "./AutomationConditionFields";
import AutomationReliabilityFields from "./AutomationReliabilityFields";
import AutomationTriggerFields from "./AutomationTriggerFields";
import type { AutomationActionDraft } from "./automationEditorModel";
import {
  automationInputFromDraft,
  createAutomationActionDraft,
  createAutomationEditorDraft,
} from "./automationEditorDraft";

const EMPTY_MEDIA_SESSIONS: MediaSession[] = [];

export default function AutomationEditor({
  data,
  automation,
  onClose,
}: {
  data: AppData;
  automation?: Automation;
  onClose: () => void;
}) {
  const create = useCreateAutomation();
  const update = useUpdateAutomation();
  const cameras = useCamerasQuery();
  const media = useMediaQuery();
  const tts = useGoogleTtsQuery();
  const sensorGroups = useMemo(() => {
    const sensors = [
      ...data.home.rooms.flatMap((room) => room.devices.flatMap((device) =>
        device.capabilities.map((capability) => ({ locationName: room.name, device, capability })),
      )),
      ...data.home.services.flatMap((device) =>
        device.capabilities.map((capability) => ({ locationName: "Services", device, capability })),
      ),
    ];
    return {
      sensors,
      numericSensors: sensors.filter(({ capability }) => typeof capability.value === "number"),
      booleanSensors: sensors.filter(({ capability }) => typeof capability.value === "boolean"),
      eventSensors: sensors.filter(({ capability }) => capability.kind === "button_event" || capability.kind === "dimmer_event"),
      controls: sensors.filter(({ device, capability }) => deviceAllowsAutomaticControl(device) && capability.writable),
    };
  }, [data.home.rooms, data.home.services]);
  const speechDevices = useMemo(() => data.home.rooms.flatMap((room) => room.devices
    .filter((device) =>
      device.available
      && deviceAllowsAutomaticControl(device)
      && device.capabilities.some((capability) => capability.writable && capability.kind === "media_source")
      && device.capabilities.some((capability) => capability.writable && capability.kind === "media_state"),
    )
    .map((device) => ({ id: device.id, name: device.name, roomName: room.name }))), [data.home.rooms]);
  const mediaSessions = media.data?.sessions ?? EMPTY_MEDIA_SESSIONS;
  const defaultLanguage = tts.data?.default_language ?? "en-gb";
  const actionContext = useMemo(() => ({
    numericSensors: sensorGroups.numericSensors,
    controls: sensorGroups.controls,
    scenes: data.scenes,
    mediaSessions,
    speechDevices,
    defaultLanguage,
  }), [data.scenes, defaultLanguage, mediaSessions, sensorGroups.controls, sensorGroups.numericSensors, speechDevices]);
  const [defaultValues] = useState(() => createAutomationEditorDraft({
    ...actionContext,
    automation,
    rooms: data.home.rooms,
  }));
  const form = useForm({
    defaultValues,
    onSubmit: async ({ value }) => {
      const input = automationInputFromDraft(value, automation, sensorGroups.controls);
      if (automation) await update.mutateAsync({ id: automation.id, input });
      else await create.mutateAsync(input);
      onClose();
    },
  });
  const draft = useStore(form.store, (state) => state.values);
  const saving = create.isPending || update.isPending;

  const updateAction = (index: number, patch: Partial<AutomationActionDraft>) => {
    form.setFieldValue("actions", (current) =>
      current.map((action, item) => item === index ? { ...action, ...patch } : action),
    );
  };
  const chooseTriggerType = (next: AutomationTrigger["type"]) => {
    form.setFieldValue("triggerType", next);
    const first = next.startsWith("boolean")
      ? sensorGroups.booleanSensors[0]
      : next === "event_received"
        ? sensorGroups.eventSensors[0]
        : next === "capability_changed"
          ? sensorGroups.sensors[0]
          : sensorGroups.numericSensors[0];
    if (first) form.setFieldValue("triggerCapability", first.capability.id);
  };

  return (
    <section className="panel [[data-theme=dark]_&]:[color:var(--text)] [[data-theme=dark]_&]:[border-color:var(--separator)] [[data-theme=dark]_&]:[background:var(--surface)] [[data-theme=dark]_&]:[box-shadow:var(--panel-shadow)] [background:var(--surface)] [border:1px_solid_var(--separator)] [border-radius:var(--panel-radius)] [padding:16px] [box-shadow:var(--panel-shadow)] [&_.title]:[margin:0_0_12px] max-[720px]:[padding:13px] [color:var(--text)] rule-editor [margin-bottom:18px] [padding:16px_18px] [&>label]:[display:grid] [&>label]:[gap:7px] [&>label]:[color:#758197] [&>label]:[font-size:11px] [&>label]:[font-weight:700] [&>label_input]:[border:1px_solid_#e1e5ec] [&>label_input]:[border-radius:10px] [&>label_input]:[background:#f8f9fc] [&>label_input]:[padding:10px_12px] [&>label_input]:[color:#182235] [&>label_input]:[outline:none] [&_input:focus]:[border-color:#3478f6] [&_input:focus]:[box-shadow:0_0_0_3px_#3478f618] [&_select:focus]:[border-color:#3478f6] [&_select:focus]:[box-shadow:0_0_0_3px_#3478f618] [[data-theme=dark]_&_input]:[color:var(--text)] [[data-theme=dark]_&_input]:[border-color:var(--separator)] [[data-theme=dark]_&_input]:[background:#121316] [[data-theme=dark]_&_select]:[color:var(--text)] [[data-theme=dark]_&_select]:[border-color:var(--separator)] [[data-theme=dark]_&_select]:[background:#121316] max-[720px]:[padding:13px] max-[720px]:[overflow:hidden] [&_input]:[border-color:var(--separator)] [&_input]:[border-radius:var(--control-radius)] [&_input]:[color:var(--text)] [&_input]:[background:var(--surface-muted)] [&_select]:[border-color:var(--separator)] [&_select]:[border-radius:var(--control-radius)] [&_select]:[color:var(--text)] [&_select]:[background:var(--surface-muted)]">
      <div className="rule-heading [display:flex] [gap:13px] [align-items:center] [margin-bottom:22px] [&>span]:[display:grid] [&>span]:[place-items:center] [&>span]:[width:43px] [&>span]:[height:43px] [&>span]:[border-radius:13px] [&>span]:[background:#eaf1ff] [&>span]:[color:#3478f6] [&_h2]:[margin:0] [&_h2]:[font-size:17px] [&_p]:[margin:3px_0_0] [&_p]:[color:#8792a3] [&_p]:[font-size:12px] [&>button]:[margin-left:auto] [&>button]:[flex:0_0_auto] [&>button]:[display:grid] [&>button]:[place-items:center] [&>button]:[width:36px] [&>button]:[height:36px] [&>button]:[padding:0] [[data-theme=dark]_&>span]:[color:#79a8ff] [[data-theme=dark]_&>span]:[background:#292a2f] max-[720px]:[&>div]:[min-width:0]">
        <span><Workflow /></span>
        <div><h2>{automation ? "Edit automation" : "Create an automation"}</h2><p>Describe when Haven should act, not the protocol underneath it.</p></div>
        <button className="icon-action [&_svg]:[width:16px] [display:grid] [place-items:center]" onClick={onClose} aria-label="Close automation editor" type="button"><X /></button>
      </div>
      <label>Name<input value={draft.name} onChange={(event) => form.setFieldValue("name", event.target.value)} /></label>
      <AutomationTriggerFields
        booleanSensors={sensorGroups.booleanSensors}
        cameraDetection={draft.cameraDetection}
        cameraEventKind={draft.cameraEventKind}
        cameras={cameras.data ?? []}
        days={draft.days}
        eventSensors={sensorGroups.eventSensors}
        eventValue={draft.eventValue}
        mediaDevice={draft.mediaDevice}
        mediaSessions={mediaSessions}
        mediaState={draft.mediaState}
        numericSensors={sensorGroups.numericSensors}
        onCameraDetectionChange={(value) => form.setFieldValue("cameraDetection", value)}
        onCameraEventKindChange={(value) => form.setFieldValue("cameraEventKind", value)}
        onDaysChange={(value) => form.setFieldValue("days", value)}
        onEventValueChange={(value) => form.setFieldValue("eventValue", value)}
        onMediaDeviceChange={(value) => form.setFieldValue("mediaDevice", value)}
        onMediaStateChange={(value) => form.setFieldValue("mediaState", value)}
        onThresholdChange={(value) => form.setFieldValue("threshold", value)}
        onTimeChange={(value) => form.setFieldValue("time", value)}
        onTriggerCameraChange={(value) => form.setFieldValue("triggerCamera", value)}
        onTriggerCapabilityChange={(value) => form.setFieldValue("triggerCapability", value)}
        onTriggerModeChange={(value) => form.setFieldValue("triggerMode", value)}
        onTriggerTypeChange={chooseTriggerType}
        sensors={sensorGroups.sensors}
        threshold={draft.threshold}
        time={draft.time}
        triggerCamera={draft.triggerCamera}
        triggerCapability={draft.triggerCapability}
        triggerMode={draft.triggerMode}
        triggerType={draft.triggerType}
      />
      <AutomationConditionFields
        conditionCapability={draft.conditionCapability}
        conditionEnd={draft.conditionEnd}
        conditionLeftCapability={draft.conditionLeftCapability}
        conditionMargin={draft.conditionMargin}
        conditionMode={draft.conditionMode}
        conditionOccupied={draft.conditionOccupied}
        conditionOperator={draft.conditionOperator}
        conditionRightCapability={draft.conditionRightCapability}
        conditionRoom={draft.conditionRoom}
        conditionStart={draft.conditionStart}
        conditionType={draft.conditionType}
        conditionValue={draft.conditionValue}
        numericSensors={sensorGroups.numericSensors}
        onConditionCapabilityChange={(value) => form.setFieldValue("conditionCapability", value)}
        onConditionEndChange={(value) => form.setFieldValue("conditionEnd", value)}
        onConditionLeftCapabilityChange={(value) => form.setFieldValue("conditionLeftCapability", value)}
        onConditionMarginChange={(value) => form.setFieldValue("conditionMargin", value)}
        onConditionModeChange={(value) => form.setFieldValue("conditionMode", value)}
        onConditionOccupiedChange={(value) => form.setFieldValue("conditionOccupied", value)}
        onConditionOperatorChange={(value) => form.setFieldValue("conditionOperator", value)}
        onConditionRightCapabilityChange={(value) => form.setFieldValue("conditionRightCapability", value)}
        onConditionRoomChange={(value) => form.setFieldValue("conditionRoom", value)}
        onConditionStartChange={(value) => form.setFieldValue("conditionStart", value)}
        onConditionTypeChange={(value) => form.setFieldValue("conditionType", value)}
        onConditionValueChange={(value) => form.setFieldValue("conditionValue", value)}
        onSunOffsetChange={(value) => form.setFieldValue("sunOffset", value)}
        rooms={data.home.rooms}
        sunOffset={draft.sunOffset}
      />
      <AutomationReliabilityFields
        executionMode={draft.executionMode}
        forSeconds={draft.forSeconds}
        hysteresis={draft.hysteresis}
        maxRuntimeSeconds={draft.maxRuntimeSeconds}
        onExecutionModeChange={(value) => form.setFieldValue("executionMode", value)}
        onForSecondsChange={(value) => form.setFieldValue("forSeconds", value)}
        onHysteresisChange={(value) => form.setFieldValue("hysteresis", value)}
        onMaxRuntimeSecondsChange={(value) => form.setFieldValue("maxRuntimeSeconds", value)}
        onRetryAttemptsChange={(value) => form.setFieldValue("retryAttempts", value)}
        onRetryDelaySecondsChange={(value) => form.setFieldValue("retryDelaySeconds", value)}
        retryAttempts={draft.retryAttempts}
        retryDelaySeconds={draft.retryDelaySeconds}
        triggerType={draft.triggerType}
      />
      <AutomationActionsFields
        actions={draft.actions}
        controls={sensorGroups.controls}
        mediaSessions={mediaSessions}
        speechDevices={speechDevices}
        speechLanguages={tts.data?.supported_languages ?? ["en-gb"]}
        numericSensors={sensorGroups.numericSensors}
        onAdd={() => form.setFieldValue("actions", (current) => [...current, createAutomationActionDraft(actionContext)])}
        onRemove={(index) => form.setFieldValue("actions", (current) => current.filter((_, item) => item !== index))}
        onUpdate={updateAction}
        scenes={data.scenes}
      />
      {(create.error || update.error) && <p role="alert">Haven couldn’t save this automation. Check each step and try again.</p>}
      <button className="primary [border:1px_solid_#0062db] [background:var(--accent)] [color:white] [border-radius:var(--control-radius)] [padding:10px_18px] [min-height:34px] [font-size:11px] [font-weight:600] save-rule [display:flex] [align-items:center] [gap:7px] [margin:18px_0_0_auto] [min-height:34px] [border:1px_solid_#0062db] [border-radius:var(--control-radius)] [background:var(--accent)] [font-size:11px] [font-weight:600]" disabled={saving || !draft.name.trim() || !draft.actions.length} onClick={() => void form.handleSubmit()} type="button">{saving ? "Saving…" : "Save automation"}</button>
    </section>
  );
}
