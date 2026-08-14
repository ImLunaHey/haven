import { useTranslation } from "react-i18next";

export default function LocalePicker() {
  const { i18n } = useTranslation();
  const select = async (locale: string) => {
    await i18n.changeLanguage(locale);
    localStorage.setItem("haven-locale", locale);
    document.documentElement.lang = locale;
  };
  return (
    <div className="locale-picker [display:grid] [grid-template-columns:1fr_1fr] [gap:7px] [&_button]:[padding:11px] [&_button]:[border:1px_solid_var(--separator)] [&_button]:[border-radius:var(--control-radius)] [&_button]:[color:var(--text)] [&_button]:[background:var(--surface-muted)] [&_button]:[font-size:10px] [&_button.selected]:[color:var(--accent)] [&_button.selected]:[border-color:color-mix(in_srgb,var(--accent)_45%,var(--separator))] [&_button.selected]:[background:var(--accent-soft)] [[data-theme=dark]_&_button.selected]:[color:#d9eaff] [[data-theme=dark]_&_button.selected]:[border-color:#41628e] [[data-theme=dark]_&_button.selected]:[background:#24334a] [&_button]:[border-color:var(--separator)]">
      <button
        className={i18n.language === "en-GB" ? "selected" : ""}
        onClick={() => select("en-GB")}
      >
        English (UK)
      </button>
      <button
        className={i18n.language === "de" ? "selected" : ""}
        onClick={() => select("de")}
      >
        Deutsch
      </button>
    </div>
  );
}
