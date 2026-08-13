import { GitBranch, KeyRound, LoaderCircle } from "lucide-react";
import { useState, type FormEvent } from "react";
import { useUpdateIntegrationSettings } from "../queries/useUpdateIntegrationSettings";
import type { IntegrationSettings } from "../types";

const inputClass = "min-h-10 min-w-0 rounded-lg border border-[var(--separator)] bg-[var(--surface)] px-3 text-xs text-[var(--text)]";

export default function GithubIntegrationForm({ settings, onCancel, onSaved }: { settings: IntegrationSettings["github"]; onCancel: () => void; onSaved: () => void }) {
  const update = useUpdateIntegrationSettings();
  const [enabled, setEnabled] = useState(settings.enabled);
  const [owner, setOwner] = useState(settings.owner);
  const [repository, setRepository] = useState(settings.repository);
  const [token, setToken] = useState("");
  const [clearToken, setClearToken] = useState(false);
  const [pollSeconds, setPollSeconds] = useState(settings.poll_seconds);
  const validOwner = /^[A-Za-z0-9](?:[A-Za-z0-9-]{0,37}[A-Za-z0-9])?$/.test(owner.trim());
  const validRepository = /^(?!\.{1,2}$)[A-Za-z0-9._-]{1,100}$/.test(repository.trim().replace(/\.git$/, ""));
  const valid = (!enabled || (validOwner && validRepository)) && pollSeconds >= 120 && pollSeconds <= 86_400;

  const submit = (event: FormEvent) => {
    event.preventDefault();
    update.mutate({
      integration: "github",
      enabled,
      owner: owner.trim(),
      repository: repository.trim().replace(/\.git$/, ""),
      token: token.trim() || (clearToken ? "" : null),
      poll_seconds: pollSeconds,
    }, { onSuccess: onSaved });
  };

  return <form className="grid gap-5 p-5 max-sm:p-4" onSubmit={submit}>
    <label className="flex cursor-pointer items-center gap-4 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><span className="grid size-10 shrink-0 place-items-center rounded-lg bg-[var(--surface)] text-[var(--accent)]"><GitBranch className="size-4.5" /></span><span className="min-w-0 flex-1"><b className="block text-xs">Monitor a GitHub repository</b><small className="mt-1 block text-[10px] leading-relaxed text-[var(--text-muted)]">Publish read-only repository health and activity through Haven's normal device, history, and automation path.</small></span><input aria-label="Monitor a GitHub repository" checked={enabled} className="peer sr-only" onChange={(event) => setEnabled(event.target.checked)} type="checkbox" /><span aria-hidden="true" className="relative h-6 w-10 shrink-0 rounded-full bg-[var(--separator-strong)] transition peer-checked:bg-[var(--accent)] peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-[var(--accent)] after:absolute after:left-0.5 after:top-0.5 after:size-5 after:rounded-full after:bg-white after:shadow-sm after:transition-transform peer-checked:after:translate-x-4" /></label>

    <div className="grid grid-cols-3 gap-2 max-sm:grid-cols-1"><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><GitBranch className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Official API</b><small className="text-[8px] text-[var(--text-muted)]">One bounded REST request</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><GitBranch className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Repository state</b><small className="text-[8px] text-[var(--text-muted)]">Issues, pushes and health</small></span></div><div className="flex items-center gap-2 rounded-lg bg-[var(--surface-muted)] p-3"><KeyRound className="size-4 text-[var(--accent)]" /><span><b className="block text-[10px]">Private optional</b><small className="text-[8px] text-[var(--text-muted)]">Token is never returned</small></span></div></div>

    <div className="grid grid-cols-2 gap-3 max-sm:grid-cols-1"><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Account or organisation<input aria-label="GitHub account" autoCapitalize="none" autoComplete="off" className={inputClass} onChange={(event) => setOwner(event.target.value)} placeholder="octocat" value={owner} /></label><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Repository<input aria-label="GitHub repository" autoCapitalize="none" autoComplete="off" className={inputClass} onChange={(event) => setRepository(event.target.value)} placeholder="Hello-World" value={repository} /></label></div>

    <section aria-labelledby="github-token-title" className="grid gap-3 rounded-xl border border-[var(--separator)] bg-[var(--surface-muted)] p-4"><div><b className="block text-xs" id="github-token-title">Private repository access</b><p className="m-0 mt-1 text-[9px] leading-relaxed text-[var(--text-muted)]">Leave this empty for public repositories. Private repositories need a fine-grained token with read-only repository metadata access.</p></div><label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Access token<input aria-label="GitHub access token" autoComplete="off" className={inputClass} disabled={clearToken} onChange={(event) => setToken(event.target.value)} placeholder={settings.token_configured ? "Stored securely — enter only to replace" : "Optional fine-grained token"} type="password" value={token} /></label>{settings.token_configured && <label className="flex items-center gap-2 text-[9px] text-[var(--text-muted)]"><input aria-label="Remove stored GitHub token" checked={clearToken} onChange={(event) => { setClearToken(event.target.checked); if (event.target.checked) setToken(""); }} type="checkbox" />Remove the stored token and use public access</label>}</section>

    <label className="grid gap-1.5 text-[9px] text-[var(--text-muted)]">Update interval in seconds<input aria-label="GitHub update interval" className={inputClass} max={86_400} min={120} onChange={(event) => setPollSeconds(event.target.valueAsNumber)} type="number" value={Number.isFinite(pollSeconds) ? pollSeconds : ""} /></label>
    <p className="m-0 rounded-lg bg-[var(--surface-muted)] px-3 py-2 text-[9px] leading-relaxed text-[var(--text-muted)]">Haven exposes connectivity, visibility, branch, issues and pull requests, stars, forks, subscribers, size, archival state, language, licence, and provider timestamps. It cannot modify the repository.</p>
    {update.isError && <p className="m-0 rounded-lg bg-[var(--danger-soft)] px-3 py-2 text-[10px] text-[var(--danger)]" role="alert">{update.error.message}</p>}
    <div className="flex justify-end gap-2 border-t border-[var(--separator)] pt-4"><button className="min-h-10 rounded-lg border border-[var(--separator)] px-4 text-xs font-medium" onClick={onCancel} type="button">Cancel</button><button className="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[var(--accent)] px-5 text-xs font-semibold text-white disabled:opacity-50" disabled={update.isPending || !valid} type="submit">{update.isPending && <LoaderCircle className="size-4 animate-spin" />}{update.isPending ? "Applying…" : "Save repository monitoring"}</button></div>
  </form>;
}
