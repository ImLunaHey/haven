import { Brain, Cctv, CircleDot, Video, Zap } from "lucide-react";
import { useManager } from "@lucid-softworks/dialog-manager";
import CameraCard from "../components/CameraCard";
import CameraDetailModal from "../components/CameraDetailModal";
import CameraEventModal from "../components/CameraEventModal";
import CameraEventTimeline from "../components/CameraEventTimeline";
import Page from "../components/Page";
import { useCamerasQuery } from "../queries/useCamerasQuery";
import { useCameraEventsQuery } from "../queries/useCameraEventsQuery";
import type { CameraDevice, CameraEvent } from "../types";
import { openHavenDialog } from "../dialogs";

export default function CamerasPage() {
  const dialogs = useManager();
  const cameras = useCamerasQuery();
  const events = useCameraEventsQuery(undefined, 100);
  if (cameras.isPending) return <div className="loading [height:70vh] [display:grid] [place-content:center] [grid-auto-flow:column] [gap:6px] [&_span]:[width:8px] [&_span]:[height:8px] [&_span]:[border-radius:50%] [&_span]:[background:#3478f6] [&_span]:animate-bounce [&_span:nth-child(2)]:[animation-delay:0.2s] [&_span:nth-child(3)]:[animation-delay:0.4s]" aria-label="Loading cameras"><span /><span /><span /></div>;
  if (cameras.isError) return <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)]"><Cctv /><h2>Cameras are unavailable</h2><p>Haven will reconnect to configured local camera integrations automatically.</p></div>;
  const openCamera = (camera: CameraDevice) => {
    openHavenDialog(dialogs, {
      id: `camera-${camera.id}`,
      ariaLabel: `${camera.name} camera details`,
      size: "xl",
      render: (close) => <CameraDetailModal camera={camera} onClose={close} />,
    });
  };
  const openEvent = (event: CameraEvent) => {
    openHavenDialog(dialogs, {
      id: `camera-event-${event.id}`,
      ariaLabel: "Camera event details",
      size: "lg",
      render: (close) => <CameraEventModal event={event} onClose={close} />,
    });
  };
  const online = cameras.data.filter((camera) => camera.online).length;
  const recording = cameras.data.filter((camera) => camera.recording).length;
  const smart = cameras.data.filter((camera) => camera.has_smart_detect).length;
  const poeReadings = cameras.data.flatMap((camera) => camera.poe_power_w == null ? [] : [camera.poe_power_w]);
  const poe = cameras.data.length > 0 && poeReadings.length === cameras.data.length
    ? poeReadings.reduce((total, reading) => total + reading, 0)
    : null;
  const metrics = [[Video, "Cameras", `${online}/${cameras.data.length} online`], [CircleDot, "Recording", `${recording} active`], [Brain, "Smart detection", `${smart} capable`], [Zap, "Camera PoE", poe == null ? "—" : `${poe.toFixed(1)} W`]] as const;
  return (
    <Page title="Cameras" sub="Private live views and health from your local camera integrations">
      <section className="grid grid-cols-4 overflow-hidden rounded-lg border border-[var(--separator)] bg-[var(--surface)] max-lg:grid-cols-2">
        {metrics.map(([Icon, label, value]) => <div key={label} className="flex min-w-0 items-center gap-3 border-r border-[var(--separator)] p-4 last:border-r-0 max-lg:[&:nth-child(even)]:border-r-0 max-lg:[&:nth-child(-n+2)]:border-b"><span className="grid size-9 shrink-0 place-items-center rounded-md bg-[var(--accent-soft)] text-[var(--accent)]"><Icon className="size-4" /></span><div className="min-w-0"><strong className="block truncate text-sm">{value}</strong><small className="block truncate text-[10px] text-[var(--text-muted)]">{label}</small></div></div>)}
      </section>
      {cameras.data.length ? <section className="mt-6 grid grid-cols-2 gap-4 max-lg:grid-cols-1">{cameras.data.map((camera) => <CameraCard key={camera.id} camera={camera} onOpen={() => openCamera(camera)} />)}</section> : <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-6"><Cctv /><h2>No cameras found</h2><p>Compatible cameras appear automatically when a local camera integration is configured.</p></div>}
      <CameraEventTimeline events={events.data ?? []} loading={events.isPending} onSelect={openEvent} />
    </Page>
  );
}
