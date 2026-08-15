import { LoaderCircle, Mic, Send, Square } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { api } from "../api";
import { encodeDoorBirdMuLaw } from "../doorbirdAudio";

type Capture = {
  context: AudioContext;
  stream: MediaStream;
  source: MediaStreamAudioSourceNode;
  processor: ScriptProcessorNode;
  silencer: GainNode;
  timer: ReturnType<typeof setTimeout>;
  chunks: Float32Array[];
};

function releaseCapture(active: Capture) {
  clearTimeout(active.timer);
  active.stream.getTracks().forEach((track) => track.stop());
  active.source.disconnect();
  active.processor.disconnect();
  active.silencer.disconnect();
  void active.context.close();
}

export default function DoorBirdTalkback({ cameraId, disabled }: { cameraId: string; disabled: boolean }) {
  const capture = useRef<Capture | null>(null);
  const [recording, setRecording] = useState(false);
  const [sending, setSending] = useState(false);
  const [message, setMessage] = useState("Claim this station as a protected device, then record up to 10 seconds and send it.");

  const finish = async () => {
    const active = capture.current;
    if (!active) return;
    capture.current = null;
    setRecording(false);
    releaseCapture(active);
    const length = active.chunks.reduce((total, chunk) => total + chunk.length, 0);
    const samples = new Float32Array(length);
    let offset = 0;
    for (const chunk of active.chunks) { samples.set(chunk, offset); offset += chunk.length; }
    if (samples.length === 0) { setMessage("No microphone audio was captured. Try again."); return; }
    setSending(true);
    setMessage("Sending protected talkback audio…");
    try {
      const audio = encodeDoorBirdMuLaw(samples, active.context.sampleRate);
      await api.doorbirdTalkback(cameraId, audio);
      setMessage("Talkback audio sent.");
    } catch (error) {
      setMessage(error instanceof Error ? error.message : "Talkback failed.");
    } finally {
      setSending(false);
    }
  };

  const begin = async () => {
    if (!window.confirm("Start protected DoorBird talkback? Your browser will request microphone access.")) return;
    if (!navigator.mediaDevices?.getUserMedia) { setMessage("This browser cannot capture microphone audio."); return; }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: { channelCount: 1, echoCancellation: true, noiseSuppression: true }, video: false });
      const context = new AudioContext();
      const source = context.createMediaStreamSource(stream);
      const processor = context.createScriptProcessor(2_048, 1, 1);
      const silencer = context.createGain();
      silencer.gain.value = 0;
      const active: Capture = { context, stream, source, processor, silencer, timer: setTimeout(() => void finish(), 10_000), chunks: [] };
      processor.onaudioprocess = (event) => active.chunks.push(new Float32Array(event.inputBuffer.getChannelData(0)));
      source.connect(processor);
      processor.connect(silencer);
      silencer.connect(context.destination);
      capture.current = active;
      await context.resume();
      setRecording(true);
      setMessage("Recording locally. Select Send when you finish speaking.");
    } catch (error) {
      setMessage(error instanceof DOMException && error.name === "NotAllowedError" ? "Microphone permission was denied." : "The microphone could not be started.");
    }
  };

  useEffect(() => () => { if (capture.current) releaseCapture(capture.current); }, []);

  return <section className="mt-5 rounded-lg border border-amber-500/35 bg-amber-500/5 p-4" aria-labelledby="doorbird-talkback-title">
    <div className="flex items-start gap-3"><span className="grid size-9 shrink-0 place-items-center rounded-lg bg-amber-500/10 text-amber-600"><Mic className="size-4" /></span><div className="min-w-0 flex-1"><h3 className="m-0 text-xs font-semibold" id="doorbird-talkback-title">Protected camera talkback</h3><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">{message}</p></div><button className="inline-flex min-h-9 items-center gap-2 rounded-lg bg-amber-600 px-3 text-[10px] font-semibold text-white disabled:opacity-50" disabled={disabled || sending} onClick={() => recording ? void finish() : void begin()} type="button">{sending ? <LoaderCircle className="size-3.5 animate-spin" /> : recording ? <Square className="size-3.5" /> : <Send className="size-3.5" />}{sending ? "Sending…" : recording ? "Send" : "Start talkback"}</button></div>
  </section>;
}
