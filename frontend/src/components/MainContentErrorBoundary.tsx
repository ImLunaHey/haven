import { Component, type ErrorInfo, type ReactNode } from "react";
import { AlertTriangle, RotateCcw } from "lucide-react";

type MainContentErrorBoundaryProps = {
  children: ReactNode;
};

type MainContentErrorBoundaryState = {
  failed: boolean;
};

export default class MainContentErrorBoundary extends Component<
  MainContentErrorBoundaryProps,
  MainContentErrorBoundaryState
> {
  state: MainContentErrorBoundaryState = { failed: false };

  static getDerivedStateFromError(): MainContentErrorBoundaryState {
    return { failed: true };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error("Haven page failed", error, info.componentStack);
  }

  render() {
    if (!this.state.failed) return this.props.children;

    return (
      <section className="mx-auto grid min-h-[55vh] max-w-xl place-items-center px-5 text-center">
        <div className="grid justify-items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-8 shadow-sm">
          <span className="grid size-11 place-items-center rounded-lg bg-amber-500/10 text-amber-600 [[data-theme=dark]_&]:text-amber-400">
            <AlertTriangle className="size-5" />
          </span>
          <h1 className="text-lg font-semibold text-[var(--text)]">
            This page hit a problem
          </h1>
          <p className="max-w-sm text-sm leading-6 text-[var(--text-muted)]">
            The rest of Haven is still running. Use the navigation to continue,
            or reload this page and try again.
          </p>
          <button
            type="button"
            className="mt-2 inline-flex h-9 items-center gap-2 rounded-md bg-[var(--accent)] px-4 text-sm font-medium text-white hover:brightness-110 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)]"
            onClick={() => window.location.reload()}
          >
            <RotateCcw className="size-4" />
            Reload page
          </button>
        </div>
      </section>
    );
  }
}
