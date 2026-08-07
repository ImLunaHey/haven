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
    <div className="appearance-picker" role="group" aria-label="Appearance">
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
