import { Link } from "react-router-dom";

export const NotFoundPage = () => (
  <div className="grid min-h-[55vh] place-items-center text-center">
    <div>
      <p className="text-xs font-semibold uppercase tracking-[0.14em] text-accent">404</p>
      <h1 className="mt-3 text-3xl font-semibold tracking-[-0.03em] text-strong">That document is not here.</h1>
      <Link className="mt-6 inline-flex min-h-11 items-center rounded-xl bg-accent px-5 text-sm font-semibold text-accent-contrast outline-none focus-visible:ring-2 focus-visible:ring-accent" to="/">
        Return to documentation
      </Link>
    </div>
  </div>
);
