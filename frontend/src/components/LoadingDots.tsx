export default function LoadingDots({
  className = "",
  label,
}: {
  className?: string;
  label: string;
}) {
  return (
    <div
      aria-label={label}
      className={`grid h-[70vh] auto-cols-max grid-flow-col place-content-center gap-1.5 ${className}`}
    >
      <span className="size-2 animate-bounce rounded-full bg-[#3478f6]" />
      <span className="size-2 animate-bounce rounded-full bg-[#3478f6] [animation-delay:200ms]" />
      <span className="size-2 animate-bounce rounded-full bg-[#3478f6] [animation-delay:400ms]" />
    </div>
  );
}
