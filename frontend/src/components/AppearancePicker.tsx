import { Laptop, Moon, Sun } from "lucide-react";
import { useTheme } from "../themeContext";
import { useTranslation } from "react-i18next";

const choices = [
  ["light", "Light", Sun],
  ["dark", "Dark", Moon],
  ["system", "Automatic", Laptop],
] as const;

export default function AppearancePicker() {
  const { t } = useTranslation();
  const { preference, setPreference } = useTheme();
  return (
    <div className="appearance-picker [display:grid] [grid-template-columns:repeat(3,1fr)] [gap:7px] [&_button]:[display:flex] [&_button]:[align-items:center] [&_button]:[justify-content:center] [&_button]:[gap:6px] [&_button]:[padding:10px_6px] [&_button]:[border:1px_solid_var(--separator)] [&_button]:[border-radius:var(--control-radius)] [&_button]:[color:var(--text)] [&_button]:[background:var(--surface-muted)] [&_button]:[font-size:10px] [&_button.selected]:[color:var(--accent)] [&_button.selected]:[border-color:color-mix(in_srgb,var(--accent)_45%,var(--separator))] [&_button.selected]:[background:var(--accent-soft)] [&_svg]:[width:14px] [[data-theme=dark]_&_button.selected]:[color:#d9eaff] [[data-theme=dark]_&_button.selected]:[border-color:#41628e] [[data-theme=dark]_&_button.selected]:[background:#24334a] [&_button]:[border-color:var(--separator)]" role="group" aria-label="Appearance">
      {choices.map(([value, label, Icon]) => (
        <button
          className={preference === value ? "selected" : ""}
          key={value}
          onClick={() => setPreference(value)}
          aria-pressed={preference === value}
        >
          <Icon />
          {t(`settings.${value === "system" ? "automatic" : value}`, { defaultValue: label })}
        </button>
      ))}
    </div>
  );
}
