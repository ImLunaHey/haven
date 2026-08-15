import { useMutation, useQueryClient } from "@tanstack/react-query";
import { BellRing, KeyRound, LoaderCircle, LogOut, ShieldCheck } from "lucide-react";
import { useRef, useState, type FormEvent } from "react";
import { api } from "../api";
import { queryKeys } from "../queries/queryKeys";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings, RingLoginInput } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)] outline-none focus:border-[var(--accent)]";

export default function RingIntegrationForm({ settings, onCancel, onSaved }: {
  settings: IntegrationSettings["ring"];
  onCancel: () => void;
  onSaved: () => void;
}) {
  const queryClient = useQueryClient();
  const update = useUpdateIntegrationSettings();
  const [username, setUsername] = useState(settings.username);
  const [password, setPassword] = useState("");
  const [otpCode, setOtpCode] = useState("");
  const hardwareId = useRef<string | null>(null);
  const [needsCode, setNeedsCode] = useState(false);
  const [enabled, setEnabled] = useState(settings.enabled);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const [timeoutSeconds, setTimeoutSeconds] = useState(settings.timeout_seconds);
  const login = useMutation({
    mutationFn: (input: RingLoginInput) => api.completeRingLogin(input),
    onSuccess: async (result) => {
      if (result.two_factor_required) {
        hardwareId.current = result.hardware_id;
        setNeedsCode(true);
        return;
      }
      setPassword("");
      setOtpCode("");
      await Promise.all([
        queryClient.invalidateQueries({ queryKey: queryKeys.integrationSettings }),
        queryClient.invalidateQueries({ queryKey: queryKeys.integrationControllers }),
      ]);
      onSaved();
    },
  });
  const pending = login.isPending || update.isPending;
  const error = login.error ?? update.error;
  const submitLogin = (event: FormEvent) => {
    event.preventDefault();
    login.mutate({
      username: username.trim(),
      password,
      otp_code: needsCode ? otpCode.trim() : null,
      hardware_id: hardwareId.current,
    });
  };
  const save = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({ integration: "ring", enabled, poll_seconds: pollSeconds, timeout_seconds: timeoutSeconds, disconnect: false }, { onSuccess: onSaved });
  };
  const disconnect = () => update.mutate({ integration: "ring", enabled: false, poll_seconds: pollSeconds, timeout_seconds: timeoutSeconds, disconnect: true }, { onSuccess: onSaved });

  if (!settings.account_connected) {
    return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submitLogin}>
      <div className="flex items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><BellRing className="size-4.5" /></span><span><b className="block text-xs">Connect your Ring account</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Haven signs in directly, stores only Ring's account tokens in your local configuration, and supports Ring's verification-code challenge.</small></span></div>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Ring account email<input aria-label="Ring account email" autoCapitalize="none" autoComplete="username" className={inputClass} disabled={needsCode} onChange={(event) => setUsername(event.target.value)} type="email" value={username} /></label>
      <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Ring account password<input aria-label="Ring account password" autoComplete="current-password" className={inputClass} disabled={needsCode} onChange={(event) => setPassword(event.target.value)} type="password" value={password} /></label>
      {needsCode && <>
        <div className="rounded-lg bg-[var(--success-soft)] px-3 py-2 text-[10px] text-[var(--success)]">Ring requested the verification code sent to your account.</div>
        <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Verification code<input aria-label="Ring verification code" autoComplete="one-time-code" className={inputClass} inputMode="numeric" maxLength={20} onChange={(event) => setOtpCode(event.target.value.replace(/\D/g, ""))} value={otpCode} /></label>
        <button className="justify-self-start text-[10px] text-[var(--accent)]" onClick={() => { setNeedsCode(false); hardwareId.current = null; setOtpCode(""); }} type="button">Use a different account</button>
      </>}
      <p className="m-0 flex items-start gap-2 rounded-lg bg-[var(--accent-soft)] px-3 py-2 text-[9px] leading-relaxed text-[var(--text-muted)]"><ShieldCheck className="mt-0.5 size-3.5 shrink-0 text-[var(--accent)]" />Your password is submitted to Ring for this login only and is never written to Haven's configuration or returned by its API.</p>
      {error && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{error.message}</p>}
      <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={pending || !username.includes("@") || password.length === 0 || (needsCode && otpCode.length < 4)} type="submit">{pending && <LoaderCircle className="size-4 animate-spin" />}{needsCode ? "Verify and connect Ring" : "Continue with Ring"}</button></div>
    </form>;
  }

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={save}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><BellRing className="size-4.5" /></span><span className="min-w-0 flex-1"><b className="block text-xs">Ring devices</b><small className="mt-1 block text-[10px] text-[var(--text-muted)]">Connected as {settings.username}</small></span><input aria-label="Ring devices" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 rounded-full bg-[var(--separator-strong)] peer-checked:bg-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:transition-transform peer-checked:after:translate-x-4" /></label>
    <div className="flex items-start gap-2 rounded-lg bg-[var(--accent-soft)] px-3 py-2 text-[9px] leading-relaxed text-[var(--text-muted)]"><KeyRound className="mt-0.5 size-3.5 shrink-0 text-[var(--accent)]" />Doorbells and cameras expose snapshots, polled motion and rings, plus advertised light, siren and motion controls. Chimes expose volume and test sounds; intercoms expose unlock. Live video is not yet available.</div>
    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Update interval in seconds<input aria-label="Ring update interval" className={inputClass} max={3600} min={15} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={pollSeconds} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Request timeout in seconds<input aria-label="Ring request timeout" className={inputClass} max={60} min={1} onChange={(event) => setTimeoutSeconds(event.target.valueAsNumber)} type="number" value={timeoutSeconds} /></label></div>
    {error && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{error.message}</p>}
    <div className="flex flex-wrap items-center justify-between gap-2 border-t border-[var(--separator)] pt-4"><button className="inline-flex min-h-10 items-center gap-2 rounded-lg border border-[var(--danger)] px-4 text-xs text-[var(--danger)] disabled:opacity-50" disabled={pending} onClick={disconnect} type="button"><LogOut className="size-3.5" />Disconnect account</button><div className="flex gap-2"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={pending || pollSeconds < 15 || pollSeconds > 3600 || timeoutSeconds < 1 || timeoutSeconds > 60} type="submit">{pending && <LoaderCircle className="size-4 animate-spin" />}Save Ring setup</button></div></div>
  </form>;
}
