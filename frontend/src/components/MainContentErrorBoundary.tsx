import { Component, type ErrorInfo, type ReactNode } from "react";
import { AlertTriangle, RotateCcw } from "lucide-react";

type MainContentErrorBoundaryProps = {
  children: ReactNode;
  showDetails?: boolean;
};

type MainContentErrorBoundaryState = {
  componentStack: string | null;
  error: Error | null;
};

export default class MainContentErrorBoundary extends Component<
  MainContentErrorBoundaryProps,
  MainContentErrorBoundaryState
> {
  state: MainContentErrorBoundaryState = {
    componentStack: null,
    error: null,
  };

  static getDerivedStateFromError(error: Error): MainContentErrorBoundaryState {
    return { componentStack: null, error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error("Haven page failed", error, info.componentStack);
    this.setState({ componentStack: info.componentStack ?? null });
  }

  render() {
    const { componentStack, error } = this.state;
    if (!error) return this.props.children;

    const errorSummary = `${error.name}: ${error.message}`;
    const errorStack = error.stack
      ? error.stack.startsWith(errorSummary)
        ? error.stack
        : `${errorSummary}\n${error.stack}`
      : errorSummary;
    const diagnostics = componentStack
      ? `${errorStack}\n\nReact component stack:${componentStack}`
      : errorStack;

    return (
      <section className="mx-auto grid min-h-[55vh] max-w-xl place-items-center px-5 text-center">
        <div className="grid w-full justify-items-center gap-3 rounded-lg border border-[var(--separator)] bg-[var(--surface)] p-8 shadow-sm">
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
          {this.props.showDetails && (
            <details className="mt-2 w-full rounded-lg border border-[var(--separator)] bg-[var(--surface-muted)] text-left" open>
              <summary className="cursor-pointer px-3 py-2 text-xs font-semibold text-[var(--text)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--accent)]">
                Crash details
              </summary>
              <p className="m-0 border-t border-[var(--separator)] px-3 pt-3 text-[10px] leading-relaxed text-[var(--text-muted)]">
                Visible only in development or to the household owner.
              </p>
              <pre className="m-3 max-h-72 overflow-auto whitespace-pre-wrap break-words rounded-md bg-[var(--canvas)] p-3 font-mono text-[10px] leading-relaxed text-[var(--text)]" tabIndex={0}>
                {diagnostics}
              </pre>
            </details>
          )}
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
