import { AudioLines, Cloud, Languages, MonitorSpeaker, Play, TriangleAlert } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import type { FormEvent } from "react";
import { useGoogleTtsQuery } from "../queries/useGoogleTtsQuery";
import { useHomeShellQuery } from "../queries/useHomeShellQuery";
import { useSynthesizeSpeech } from "../queries/useSynthesizeSpeech";

const languageDisplayNames = new Intl.DisplayNames(undefined, { type: "language" });
const expiryTimeFormatter = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit" });

function languageName(code: string) {
  try {
    return languageDisplayNames.of(code) ?? code;
  } catch {
    return code;
  }
}

export default function TtsPanel() {
  const info = useGoogleTtsQuery();
  const shell = useHomeShellQuery();
  const synthesis = useSynthesizeSpeech();
  const [text, setText] = useState("Dinner is ready.");
  const [language, setLanguage] = useState("");
  const [tld, setTld] = useState("");
  const [slow, setSlow] = useState(false);
  const [rendererId, setRendererId] = useState("preview");
  const renderers = useMemo(
    () => shell.data?.home.rooms.flatMap((room) => room.devices).filter((device) =>
      device.available
      && device.capabilities.some((capability) => capability.kind === "media_source" && capability.writable)
      && device.capabilities.some((capability) => capability.kind === "media_state" && capability.writable),
    ) ?? [],
    [shell.data],
  );
  useEffect(() => {
    if (!language && info.data) setLanguage(info.data.default_language);
    if (!tld && info.data) setTld(info.data.default_tld);
  }, [info.data, language, tld]);

  const renderer = renderers.find((device) => device.id === rendererId);
  const submit = (event: FormEvent) => {
    event.preventDefault();
    const source = renderer?.capabilities.find((capability) => capability.kind === "media_source");
    const playback = renderer?.capabilities.find((capability) => capability.kind === "media_state");
    synthesis.mutate({
      input: { text: text.trim(), language: language || null, tld: tld || null, slow },
      renderer: renderer && source && playback ? {
        deviceId: renderer.id,
        sourceCapabilityId: source.id,
        playbackCapabilityId: playback.id,
      } : undefined,
    });
  };

  if (info.isPending) {
    return <section className="mt-3 min-h-64 animate-pulse rounded-xl border border-[var(--separator)] bg-[var(--surface)]" aria-label="Loading speech service" />;
  }
  if (info.isError) {
    return <div className="empty [height:70vh] [display:flex] [flex-direction:column] [align-items:center] [justify-content:center] [text-align:center] [color:#8190a6] [&_svg]:[width:45px] [&_svg]:[height:45px] [&_h2]:[color:#253047] [[data-theme=dark]_&_h2]:[color:var(--text)] mt-6"><TriangleAlert /><h2>Speech service unavailable</h2><p>Haven will retry without a manual refresh.</p></div>;
  }

  const enabled = info.data.enabled;
  const selectedTarget = renderer?.name ?? "this browser";
  return (
    <section className="mt-3 overflow-hidden rounded-xl border border-[var(--separator)] bg-[var(--surface)] shadow-sm">
      <div className="grid gap-5 p-5 lg:grid-cols-[minmax(0,1.2fr)_minmax(280px,.8fr)]">
        <form className="min-w-0" onSubmit={submit}>
          <div className="flex items-start justify-between gap-3">
            <div>
              <p className="m-0 text-[9px] font-bold uppercase tracking-[.1em] text-[var(--accent)]">Household voice</p>
              <h2 className="mb-1 mt-1 text-lg font-semibold tracking-tight">Say something naturally</h2>
              <p className="m-0 text-[10px] leading-4 text-[var(--text-muted)]">Generate a short announcement, preview it here, or send it through a local Cast or DLNA renderer.</p>
            </div>
            <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--accent-soft)] text-[var(--accent)]"><AudioLines className="size-5" /></span>
          </div>
          <label className="mt-5 block text-[10px] font-medium">
            Announcement
            <textarea
              aria-label="Announcement"
              className="mt-1.5 min-h-28 w-full resize-y rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] p-3 text-sm leading-6 text-[var(--text)] outline-none transition focus:border-[var(--accent)]"
              disabled={!enabled}
              maxLength={1000}
              onChange={(event) => setText(event.target.value)}
              value={text}
            />
          </label>
          <div className="mt-1 flex justify-between text-[9px] text-[var(--text-muted)]"><span>Google Translate speech is generated only when requested.</span><span className="tabular-nums">{text.length}/1000</span></div>
          <div className="mt-4 grid gap-3 sm:grid-cols-3">
            <label className="grid gap-1 text-[9px] text-[var(--text-muted)]"><span className="flex items-center gap-1"><Languages className="size-3" />Language</span><select aria-label="Speech language" className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2 text-[10px] text-[var(--text)]" disabled={!enabled} onChange={(event) => setLanguage(event.target.value)} value={language}>{info.data.supported_languages.map((code) => <option key={code} value={code}>{languageName(code)} · {code}</option>)}</select></label>
            <label className="grid gap-1 text-[9px] text-[var(--text-muted)]"><span className="flex items-center gap-1"><Cloud className="size-3" />Voice region</span><select aria-label="Speech voice region" className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2 text-[10px] text-[var(--text)]" disabled={!enabled} onChange={(event) => setTld(event.target.value)} value={tld}>{info.data.suggested_tlds.map((value) => <option key={value} value={value}>google.{value}</option>)}</select></label>
            <label className="grid gap-1 text-[9px] text-[var(--text-muted)]"><span className="flex items-center gap-1"><MonitorSpeaker className="size-3" />Play on</span><select aria-label="Speech target renderer" className="min-h-10 rounded-md border border-[var(--separator)] bg-[var(--surface-muted)] px-2 text-[10px] text-[var(--text)]" disabled={!enabled} onChange={(event) => setRendererId(event.target.value)} value={rendererId}><option value="preview">This browser</option>{renderers.map((device) => <option key={device.id} value={device.id}>{device.name}</option>)}</select></label>
          </div>
          <div className="mt-4 flex flex-wrap items-center justify-between gap-3">
            <label className="flex items-center gap-2 text-[10px] text-[var(--text-muted)]"><input checked={slow} className="size-4 accent-[var(--accent)]" disabled={!enabled} onChange={(event) => setSlow(event.target.checked)} type="checkbox" />Speak slowly</label>
            <button className="inline-flex min-h-10 items-center justify-center gap-2 rounded-md bg-[var(--accent)] px-4 text-[10px] font-semibold text-white disabled:cursor-not-allowed disabled:opacity-50" disabled={!enabled || !text.trim() || synthesis.isPending} type="submit"><Play className="size-3.5" />{synthesis.isPending ? "Preparing voice…" : renderer ? `Speak on ${renderer.name}` : "Generate preview"}</button>
          </div>
        </form>

        <aside className="min-w-0 border-t border-[var(--separator)] pt-5 lg:border-l lg:border-t-0 lg:pl-5 lg:pt-0">
          <p className="m-0 text-[9px] font-bold uppercase tracking-[.1em] text-[var(--text-muted)]">Now prepared for</p>
          <strong className="mt-1 block truncate text-base">{selectedTarget}</strong>
          {synthesis.data ? (
            <div className="mt-4 rounded-lg bg-[var(--surface-muted)] p-4">
              <p className="m-0 text-[10px] text-[var(--text-muted)]">Fresh audio · expires {expiryTimeFormatter.format(new Date(synthesis.data.expires_at))}</p>
              {!renderer && <audio aria-label="Speech preview" className="mt-3 w-full" controls src={synthesis.data.audio_url} />}
              {renderer && <p className="mb-0 mt-3 text-xs leading-5">The renderer accepted the generated audio through Haven’s normal media command path.</p>}
            </div>
          ) : (
            <div className="mt-4 grid min-h-32 place-items-center rounded-lg border border-dashed border-[var(--separator-strong)] bg-[var(--surface-muted)] p-4 text-center text-[10px] leading-5 text-[var(--text-muted)]">Your next announcement will appear here with native playback controls.</div>
          )}
          {!enabled && <p className="mt-4 rounded-lg bg-[color-mix(in_srgb,var(--warning)_8%,var(--surface))] p-3 text-[10px] leading-4 text-[var(--text-muted)]"><TriangleAlert className="mr-1 inline size-3.5 text-[var(--warning)]" />Enable <code>google_translate.enabled</code> in <code>haven.toml</code>. Configuration changes hot-reload.</p>}
          {synthesis.isError && <p className="mt-4 rounded-lg bg-[var(--danger-soft)] p-3 text-[10px] text-[var(--danger)]" role="alert">Speech could not be generated or the selected renderer rejected it.</p>}
          {enabled && !info.data.renderer_automation_ready && <p className="mt-4 text-[9px] leading-4 text-[var(--text-muted)]">Set <code>google_translate.public_url</code> to a LAN-reachable Haven URL before using generated speech in unattended automations.</p>}
        </aside>
      </div>
    </section>
  );
}
