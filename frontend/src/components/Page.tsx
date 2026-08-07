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
      <header className="page-header">
        <div>
          <h1>{title}</h1>
          <p>{sub}</p>
        </div>
      </header>
      {children}
    </>
  );
}
