export default function AutomationToggle({
  enabled,
  disabled,
  name,
  onChange,
}: {
  enabled: boolean;
  disabled: boolean;
  name: string;
  onChange: () => void;
}) {
  return (
    <button
      type="button"
      className="automation-toggle"
      data-enabled={enabled}
      disabled={disabled}
      aria-label={`${enabled ? "Disable" : "Enable"} ${name}`}
      aria-pressed={enabled}
      onClick={onChange}
    >
      <span aria-hidden="true" />
    </button>
  );
}
