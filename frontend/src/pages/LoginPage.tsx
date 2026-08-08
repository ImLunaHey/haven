import { useState } from "react";
import type { FormEvent } from "react";
import { ArrowRight, Home, LoaderCircle, LockKeyhole } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useLogin } from "../queries/useLogin";

export default function LoginPage() {
  const { t } = useTranslation();
  const login = useLogin();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");

  const submit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (username.trim() && password) {
      login.mutate({ username: username.trim(), password });
    }
  };

  return (
    <main className="login-page">
      <section className="login-card" aria-labelledby="login-title">
        <div className="login-brand" aria-hidden="true">
          <Home />
        </div>
        <p className="login-eyebrow">Haven</p>
        <h1 id="login-title">{t("auth.welcome")}</h1>
        <p className="login-intro">{t("auth.intro")}</p>
        <form onSubmit={submit}>
          <label>
            <span>{t("auth.username")}</span>
            <input
              autoCapitalize="none"
              autoComplete="username"
              autoFocus
              name="username"
              onChange={(event) => setUsername(event.target.value)}
              spellCheck={false}
              value={username}
            />
          </label>
          <label>
            <span>{t("auth.password")}</span>
            <input
              autoComplete="current-password"
              name="password"
              onChange={(event) => setPassword(event.target.value)}
              type="password"
              value={password}
            />
          </label>
          {login.isError && (
            <p className="login-error" role="alert">
              {t("auth.failed")}
            </p>
          )}
          <button
            className="login-submit"
            disabled={login.isPending || !username.trim() || !password}
            type="submit"
          >
            <span>{t("auth.signIn")}</span>
            {login.isPending ? (
              <LoaderCircle className="login-spinner" />
            ) : (
              <ArrowRight />
            )}
          </button>
        </form>
        <div className="login-local">
          <LockKeyhole />
          <span>
            <b>{t("auth.localTitle")}</b>
            <small>{t("auth.localHelp")}</small>
          </span>
        </div>
      </section>
    </main>
  );
}
