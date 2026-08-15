import { useMutation, useQueryClient } from "@tanstack/react-query";
import { Bot, KeyRound, LoaderCircle, LogOut, Mail } from "lucide-react";
import { useState, type FormEvent } from "react";
import { api } from "../api";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import { queryKeys } from "../queries/queryKeys";
import type { IntegrationSettings, RoborockLoginContext } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]";

export default function RoborockIntegrationForm({ settings, onCancel, onSaved }: {
  settings: IntegrationSettings["roborock"];
  onCancel: () => void;
  onSaved: () => void;
}) {
  const client = useQueryClient();
  const update = useUpdateIntegrationSettings();
  const [email, setEmail] = useState(settings.email);
  const [region, setRegion] = useState("auto");
  const [context, setContext] = useState<RoborockLoginContext | null>(null);
  const [code, setCode] = useState("");
  const [requestPending, setRequestPending] = useState(false);
  const [requestError, setRequestError] = useState<Error | null>(null);
  const [enabled, setEnabled] = useState(settings.enabled);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const login = useMutation({
    mutationFn: (input: { context: RoborockLoginContext; code: string }) => api.completeRoborockLogin(input),
    onSuccess: (next) => {
      client.setQueryData(queryKeys.integrationSettings, next);
      void client.invalidateQueries({ queryKey: queryKeys.integrationControllers });
      onSaved();
    },
  });
  const pending = requestPending || login.isPending || update.isPending;
  const error = requestError ?? login.error ?? update.error;

  const sendCode = async (event: FormEvent) => {
    event.preventDefault();
    setRequestPending(true);
    setRequestError(null);
    try {
      setContext(await api.requestRoborockCode({ email: email.trim(), region }));
    } catch (reason) {
      setRequestError(reason instanceof Error ? reason : new Error("Roborock could not send a sign-in code"));
    } finally {
      setRequestPending(false);
    }
  };
  const connect = (event: FormEvent) => {
    event.preventDefault();
    if (context) login.mutate({ context, code: code.trim() });
  };
  const save = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({ integration: "roborock", enabled, poll_seconds: pollSeconds, timeout_seconds: timeoutSeconds, disconnect: false }, { onSuccess: onSaved });
  };
  const disconnect = () => update.mutate({ integration: "roborock", enabled: false, poll_seconds: pollSeconds, timeout_seconds: timeoutSeconds, disconnect: true }, { onSuccess: onSaved });

  if (!settings.account_connected) {
    return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={context ? connect : sendCode}>
      <div className="flex items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Bot className="size-4.5" /></span><span><b className="block text-xs">Connect your Roborock account</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Haven signs in with the one-time code Roborock sends to your email. Your account token and device keys stay in the local configuration.</small></span></div>
      {!context ? <>
        <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Roborock account email<input aria-label="Roborock account email" autoCapitalize="none" autoComplete="email" className={inputClass} onChange={(event) => setEmail(event.target.value)} type="email" value={email} /></label>
        <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Account region<select aria-label="Roborock account region" className={inputClass} onChange={(event) => setRegion(event.target.value)} value={region}><option value="auto">Detect automatically</option><option value="eu">Europe</option><option value="us">United States</option><option value="cn">China</option><option value="ru">Russia</option></select></label>
        <p className="m-0 flex items-start gap-2 rounded-lg bg-[var(--accent-soft)] px-3 py-2 text-[9px] leading-relaxed text-[var(--text-muted)]"><Mail className="mt-0.5 size-3.5 shrink-0 text-[var(--accent)]" />Roborock will email a short-lived sign-in code. Haven never asks for or stores your Roborock password.</p>
      </> : <>
        <div className="rounded-lg bg-[var(--success-soft)] px-3 py-2 text-[10px] text-[var(--success)]">Code sent to {context.email}</div>
        <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Email sign-in code<input aria-label="Roborock sign-in code" autoComplete="one-time-code" className={inputClass} inputMode="numeric" maxLength={20} onChange={(event) => setCode(event.target.value.replace(/\D/g, ""))} value={code} /></label>
        <button className="justify-self-start text-[10px] text-[var(--accent)]" onClick={() => { setContext(null); setCode(""); }} type="button">Use a different email or region</button>
      </>}
      {error && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{error.message}</p>}
      <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={pending || (!context ? !email.includes("@") : code.length < 4)} type="submit">{pending && <LoaderCircle className="size-4 animate-spin" />}{context ? "Connect Roborock" : "Send sign-in code"}</button></div>
    </form>;
  }

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={save}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><Bot className="size-4.5" /></span><span className="min-w-0 flex-1"><b className="block text-xs">Roborock vacuums</b><small className="mt-1 block text-[10px] text-[var(--text-muted)]">Connected as {settings.email}</small></span><input aria-label="Roborock vacuums" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 rounded-full bg-[var(--separator-strong)] peer-checked:bg-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:transition-transform peer-checked:after:translate-x-4" /></label>
    <div className="flex items-start gap-2 rounded-lg bg-[var(--accent-soft)] px-3 py-2 text-[9px] leading-relaxed text-[var(--text-muted)]"><KeyRound className="mt-0.5 size-3.5 shrink-0 text-[var(--accent)]" />V1 vacuums expose live battery, cleaning state, area, duration and start, pause, stop, dock and locate controls. Other device generations remain visible but read-only until their distinct protocols are certified.</div>
    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Update interval in seconds<input aria-label="Roborock update interval" className={inputClass} max={3600} min={30} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={pollSeconds} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout in seconds<input aria-label="Roborock request timeout" className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={timeoutSeconds} /></label></div>
    {error && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{error.message}</p>}
    <div className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--separator)] pt-4"><button className="inline-flex min-h-10 items-center gap-2 rounded-lg border border-[var(--danger)] px-4 text-xs text-[var(--danger)] disabled:opacity-50" disabled={pending} onClick={disconnect} type="button"><LogOut className="size-3.5" />Disconnect account</button><div className="flex gap-2"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={pending || pollSeconds < 30 || pollSeconds > 3600 || timeoutSeconds < 1 || timeoutSeconds > 60} type="submit">{pending && <LoaderCircle className="size-4 animate-spin" />}Save Roborock setup</button></div></div>
  </form>;
}
