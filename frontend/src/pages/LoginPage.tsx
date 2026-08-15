import { useState } from "react";
import type { FormEvent } from "react";
import { ArrowLeft, ArrowRight, Home, KeyRound, LoaderCircle, LockKeyhole } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useLogin } from "../queries/useLogin";
import { useGuestLogin } from "../queries/useGuestLogin";
import { usePasskeyRetry, useRecoveryLogin } from "../queries/useRecoveryLogin";

export default function LoginPage() {
  const { t } = useTranslation();
  const login = useLogin();
  const guestLogin = useGuestLogin();
  const recoveryLogin = useRecoveryLogin();
  const passkeyRetry = usePasskeyRetry();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [recoveryCode, setRecoveryCode] = useState("");
  const recoveryRequired = login.data?.recoveryRequired === true;

  const submit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (recoveryRequired && recoveryCode.trim()) {
      recoveryLogin.mutate(recoveryCode.trim());
    } else if (username.trim() && password) {
      login.mutate({ username: username.trim(), password });
    }
  };

  const restart = () => {
    login.reset();
    recoveryLogin.reset();
    passkeyRetry.reset();
    setRecoveryCode("");
  };

  return (
    <main className="relative isolate col-span-full grid min-h-screen max-w-none place-items-center overflow-hidden px-5 py-9 before:absolute before:-z-10 before:size-[420px] before:translate-x-[38vw] before:-translate-y-[34vh] before:rounded-full before:bg-[#dce7fb] before:opacity-[.58] before:blur-[110px] before:content-[''] [[data-theme=dark]_&]:before:bg-[#30343d] [[data-theme=dark]_&]:before:opacity-50 max-md:px-3.5 max-md:py-[max(20px,env(safe-area-inset-top))]">
      <section className="w-full max-w-[410px] rounded-[30px] border border-[#ffffffc7] bg-[#ffffffd9] px-[42px] pb-[34px] pt-[42px] shadow-[0_28px_90px_#2938561a] backdrop-blur-[28px] [[data-theme=dark]_&]:border-[#2d2e33] [[data-theme=dark]_&]:bg-[#18191cdd] [[data-theme=dark]_&]:shadow-[0_28px_90px_#0008] max-md:rounded-[25px] max-md:px-[25px] max-md:pb-[27px] max-md:pt-8" aria-labelledby="login-title">
        <div className="mb-[23px] grid size-12 place-items-center rounded-[15px] bg-[#3478f6] text-white shadow-[0_9px_24px_#3478f647]" aria-hidden="true">
          <Home className="size-[23px]" />
        </div>
        <p className="mb-2 mt-0 text-[11px] font-bold uppercase tracking-[.08em] text-[var(--accent)]">Haven</p>
        <h1 className="m-0 text-[clamp(30px,5vw,38px)] tracking-[-.04em]" id="login-title">{t("auth.welcome")}</h1>
        <p className="mb-[29px] mt-[9px] text-[13px] leading-normal text-[var(--text-muted)]">{recoveryRequired ? "Your password was accepted. Finish MFA with a one-time recovery code." : t("auth.intro")}</p>
        <form className="grid gap-[15px]" onSubmit={submit}>
          {recoveryRequired ? <>
            <div className="flex items-start gap-3 rounded-[13px] border border-[var(--separator)] bg-[var(--surface-muted)] p-3"><KeyRound className="mt-0.5 size-4 shrink-0 text-[var(--accent)]" /><p className="m-0 text-[10px] leading-relaxed text-[var(--text-muted)]">{login.data?.passkeyError} Enter one of the recovery codes you saved when setting up MFA.</p></div>
            <label className="grid gap-[7px]">
              <span className="pl-0.5 text-[10px] font-semibold text-[var(--text-muted)]">Recovery code</span>
              <input autoCapitalize="characters" autoComplete="one-time-code" className="h-12 w-full rounded-[13px] border border-[var(--separator)] bg-[#f8f9fb] px-[15px] font-mono text-[15px]! uppercase text-[var(--text)] outline-none [[data-theme=dark]_&]:bg-[#101113]" name="recovery-code" onChange={(event) => setRecoveryCode(event.target.value)} spellCheck={false} value={recoveryCode} />
            </label>
            {(recoveryLogin.isError || passkeyRetry.isError) && <p className="mx-0.5 mb-0 mt-[-2px] text-[11px] text-[#bc3f4b]" role="alert">{recoveryLogin.error?.message ?? passkeyRetry.error?.message}</p>}
            <button className="mt-1 flex h-[50px] cursor-pointer items-center justify-between rounded-[14px] border-0 bg-[#1d2027] pl-[18px] pr-[15px] text-xs! font-semibold text-white! disabled:opacity-[.42] [[data-theme=dark]_&]:bg-[#f1f1f2] [[data-theme=dark]_&]:text-[#151619]!" disabled={recoveryLogin.isPending || !recoveryCode.trim()} type="submit"><span>Use recovery code</span>{recoveryLogin.isPending ? <LoaderCircle className="size-[18px] animate-spin" /> : <ArrowRight className="size-[18px]" />}</button>
            <button className="flex h-11 items-center justify-center rounded-[14px] border border-[var(--separator)] bg-transparent text-[11px] font-semibold text-[var(--text)] disabled:opacity-40" disabled={passkeyRetry.isPending || recoveryLogin.isPending} onClick={() => passkeyRetry.mutate()} type="button">{passkeyRetry.isPending && <LoaderCircle className="mr-2 size-4 animate-spin" />}Try passkey again</button>
            <button className="flex h-10 items-center justify-center gap-2 rounded-[14px] border-0 bg-transparent text-[10px] font-semibold text-[var(--text-muted)]" onClick={restart} type="button"><ArrowLeft className="size-3.5" />Back to sign in</button>
          </> : <>
          <label className="grid gap-[7px]">
            <span className="pl-0.5 text-[10px] font-semibold text-[var(--text-muted)]">{t("auth.username")}</span>
            <input
              className="h-12 w-full rounded-[13px] border border-[var(--separator)] bg-[#f8f9fb] px-[15px] text-[15px]! text-[var(--text)] outline-none transition-[border-color,box-shadow,background] duration-150 focus:border-[#3478f699] focus:bg-white focus:shadow-[0_0_0_4px_#3478f617] [[data-theme=dark]_&]:border-[#36373c] [[data-theme=dark]_&]:bg-[#101113] [[data-theme=dark]_&]:focus:border-[#777980] [[data-theme=dark]_&]:focus:bg-[#0b0c0e] [[data-theme=dark]_&]:focus:shadow-[0_0_0_4px_#ffffff0a]"
              autoCapitalize="none"
              autoComplete="username"
              name="username"
              onChange={(event) => setUsername(event.target.value)}
              spellCheck={false}
              value={username}
            />
          </label>
          <label className="grid gap-[7px]">
            <span className="pl-0.5 text-[10px] font-semibold text-[var(--text-muted)]">{t("auth.password")}</span>
            <input
              className="h-12 w-full rounded-[13px] border border-[var(--separator)] bg-[#f8f9fb] px-[15px] text-[15px]! text-[var(--text)] outline-none transition-[border-color,box-shadow,background] duration-150 focus:border-[#3478f699] focus:bg-white focus:shadow-[0_0_0_4px_#3478f617] [[data-theme=dark]_&]:border-[#36373c] [[data-theme=dark]_&]:bg-[#101113] [[data-theme=dark]_&]:focus:border-[#777980] [[data-theme=dark]_&]:focus:bg-[#0b0c0e] [[data-theme=dark]_&]:focus:shadow-[0_0_0_4px_#ffffff0a]"
              autoComplete="current-password"
              name="password"
              onChange={(event) => setPassword(event.target.value)}
              type="password"
              value={password}
            />
          </label>
          {login.isError && (
            <p className="mx-0.5 mb-0 mt-[-2px] text-[11px] text-[#bc3f4b]" role="alert">
              {login.error.message || t("auth.failed")}
            </p>
          )}
          <button
            className="mt-1 flex h-[50px] cursor-pointer items-center justify-between rounded-[14px] border-0 bg-[#1d2027] pl-[18px] pr-[15px] text-xs! font-semibold text-white! transition-[transform,opacity,background] duration-150 hover:not-disabled:-translate-y-px hover:not-disabled:bg-[#08090b] disabled:cursor-default disabled:opacity-[.42] [[data-theme=dark]_&]:bg-[#f1f1f2] [[data-theme=dark]_&]:text-[#151619]! [[data-theme=dark]_&]:hover:not-disabled:bg-white"
            disabled={login.isPending || !username.trim() || !password}
            type="submit"
          >
            <span>{t("auth.signIn")}</span>
            {login.isPending ? (
              <LoaderCircle className="size-[18px] animate-spin" />
            ) : (
              <ArrowRight className="size-[18px]" />
            )}
          </button>
          <button
            className="flex h-11 cursor-pointer items-center justify-center rounded-[14px] border border-[var(--separator)] bg-transparent text-[11px] font-semibold text-[var(--text)] disabled:opacity-40"
            disabled={login.isPending || guestLogin.isPending}
            onClick={() => guestLogin.mutate()}
            type="button"
          >
            {guestLogin.isPending ? <LoaderCircle className="mr-2 size-4 animate-spin" /> : null}
            {t("auth.continueAsGuest")}
          </button>
          {guestLogin.isError && <p className="m-0 text-[10px] text-[#bc3f4b]" role="alert">{t("auth.guestUnavailable")}</p>}
          </>}
        </form>
        <div className="mt-[25px] flex items-center gap-2.5 border-t border-[var(--separator)] pt-[21px]">
          <LockKeyhole className="size-4 text-[#398c6b]" />
          <span className="flex flex-col">
            <b className="text-[10px]">{t("auth.localTitle")}</b>
            <small className="mt-0.5 text-[9px] text-[var(--text-muted)]">{t("auth.localHelp")}</small>
          </span>
        </div>
      </section>
    </main>
  );
}
