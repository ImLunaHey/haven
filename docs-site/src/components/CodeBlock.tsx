interface CodeBlockProps {
  children: string;
  label: string;
}

export const CodeBlock = ({ children, label }: CodeBlockProps) => (
  <div className="w-full min-w-0 max-w-full overflow-hidden rounded-2xl border border-line bg-code shadow-sm">
    <div className="border-b border-code-line px-4 py-2.5 text-[11px] font-semibold uppercase tracking-[0.1em] text-code-muted">
      {label}
    </div>
    <pre className="overflow-x-auto p-4 text-[13px] leading-6 text-code-text">
      <code>{children}</code>
    </pre>
  </div>
);
