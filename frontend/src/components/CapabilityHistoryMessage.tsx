export default function CapabilityHistoryMessage({ message }: { message: string }) {
  return (
    <div className="grid min-h-56 place-items-center rounded-lg bg-[var(--surface-muted)] px-4 text-center text-[10px] text-[var(--text-muted)]">
      {message}
    </div>
  );
}
