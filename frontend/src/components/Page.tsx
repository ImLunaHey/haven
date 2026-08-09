import type { ReactNode } from "react";
export default function Page({
  title,
  sub,
  children,
}: {
  title: string;
  sub: string;
  children: ReactNode;
}) {
  return (
    <>
      <header className="mb-5 flex items-center justify-between max-[720px]:!hidden">
        <div>
          <h1 className="mb-1 text-[26px] font-semibold tracking-[-.65px]">{title}</h1>
          <p className="m-0 text-xs text-[var(--text-muted)]">{sub}</p>
        </div>
      </header>
      {children}
    </>
  );
}
