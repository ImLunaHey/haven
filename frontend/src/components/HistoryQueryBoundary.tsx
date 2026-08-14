import { Component, Suspense, type ErrorInfo, type ReactNode } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { queryKeys } from "../queries/queryKeys";
import CapabilityHistoryMessage from "./CapabilityHistoryMessage";

type ErrorBoundaryProps = {
  children: ReactNode;
  onRetry: () => void;
  resetKey: string;
};

type ErrorBoundaryState = {
  failed: boolean;
  resetKey: string;
};

class HistoryErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = { failed: false, resetKey: this.props.resetKey };

  static getDerivedStateFromError() {
    return { failed: true };
  }

  static getDerivedStateFromProps(props: ErrorBoundaryProps, state: ErrorBoundaryState) {
    return props.resetKey === state.resetKey
      ? null
      : { failed: false, resetKey: props.resetKey };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error("Haven history chart failed", error, info.componentStack);
  }

  render() {
    if (!this.state.failed) return this.props.children;

    return (
      <div className="grid min-h-56 place-items-center rounded-lg bg-[var(--surface-muted)] px-4 text-center text-[10px] text-[var(--text-muted)]" role="alert">
        <div>
          <p className="m-0">History will return when the backend reconnects.</p>
          <button
            className="mt-3 rounded-md border border-[var(--separator)] bg-[var(--surface)] px-3 py-2 font-semibold text-[var(--text)]"
            onClick={() => {
              this.props.onRetry();
              this.setState({ failed: false });
            }}
            type="button"
          >
            Try again
          </button>
        </div>
      </div>
    );
  }
}

export default function HistoryQueryBoundary({
  capabilityId,
  children,
  loadingMessage,
  range,
}: {
  capabilityId: string;
  children: ReactNode;
  loadingMessage: string;
  range: string;
}) {
  const queryClient = useQueryClient();
  const queryKey = queryKeys.history(capabilityId, range);

  return (
    <HistoryErrorBoundary
      onRetry={() => {
        void queryClient.resetQueries({ exact: true, queryKey });
      }}
      resetKey={`${capabilityId}:${range}`}
    >
      <Suspense fallback={<CapabilityHistoryMessage message={loadingMessage} />}>
        {children}
      </Suspense>
    </HistoryErrorBoundary>
  );
}
