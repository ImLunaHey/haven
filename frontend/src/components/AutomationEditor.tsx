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
    <section className="mb-4.5 rounded-[var(--panel-radius)] border border-[var(--separator)] bg-[var(--surface)] px-4.5 py-4 text-[var(--text)] shadow-[var(--panel-shadow)] [&>label]:grid [&>label]:gap-[7px] [&>label]:text-[11px] [&>label]:font-bold [&>label]:text-[#758197] [&>label>input]:border [&>label>input]:border-[#e1e5ec] [&>label>input]:px-3 [&>label>input]:py-2.5 [&>label>input]:outline-none [&_input]:rounded-[var(--control-radius)] [&_input]:border-[var(--separator)] [&_input]:bg-[var(--surface-muted)] [&_input]:text-[var(--text)] [&_input:focus]:border-[#3478f6] [&_input:focus]:shadow-[0_0_0_3px_#3478f618] [&_select]:rounded-[var(--control-radius)] [&_select]:border-[var(--separator)] [&_select]:bg-[var(--surface-muted)] [&_select]:text-[var(--text)] [&_select:focus]:border-[#3478f6] [&_select:focus]:shadow-[0_0_0_3px_#3478f618] max-[720px]:overflow-hidden max-[720px]:p-[13px]">
      <div className="mb-5.5 flex items-center gap-[13px] [&>button]:ml-auto [&>button]:grid [&>button]:size-9 [&>button]:shrink-0 [&>button]:place-items-center [&>button]:p-0 [&>span]:grid [&>span]:size-[43px] [&>span]:place-items-center [&>span]:rounded-[13px] [&>span]:bg-[#eaf1ff] [&>span]:text-[#3478f6] [&_h2]:m-0 [&_h2]:text-[17px] [&_p]:mb-0 [&_p]:mt-[3px] [&_p]:text-xs [&_p]:text-[#8792a3] [[data-theme=dark]_&>span]:bg-[#292a2f] [[data-theme=dark]_&>span]:text-[#79a8ff] max-[720px]:[&>div]:min-w-0">
        <span><Workflow /></span>
        <div><h2>{automation ? "Edit automation" : "Create an automation"}</h2><p>Describe when Haven should act, not the protocol underneath it.</p></div>
        <button className="grid place-items-center [&_svg]:w-4" onClick={onClose} aria-label="Close automation editor" type="button"><X /></button>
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
      <button className="ml-auto mt-4.5 flex min-h-8.5 items-center gap-[7px] rounded-[var(--control-radius)] border border-[#0062db] bg-[var(--accent)] px-4.5 py-2.5 text-[11px] font-semibold text-white" disabled={saving || !draft.name.trim() || !draft.actions.length} onClick={() => void form.handleSubmit()} type="button">{saving ? "Saving…" : "Save automation"}</button>
    </section>
  );
}
