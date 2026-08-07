import { useTranslation } from "react-i18next";

export default function LocalePicker() {
  const { i18n } = useTranslation();
  const select = async (locale: string) => {
    await i18n.changeLanguage(locale);
    localStorage.setItem("haven-locale", locale);
    document.documentElement.lang = locale;
  };
  return (
    <div className="locale-picker">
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
