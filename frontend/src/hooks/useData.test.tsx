import { act, cleanup, render, screen } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { queryKeys } from "../queries/queryKeys";
import useAppData from "./useData";

vi.mock("../queries/useHomeShellQuery", () => ({
  useHomeShellQuery: () => ({
    data: undefined,
    isError: false,
    refetch: vi.fn().mockResolvedValue(undefined),
  }),
}));

class FakeWebSocket {
  static instances: FakeWebSocket[] = [];
  readonly url: string;
  onopen: ((event: Event) => void) | null = null;
  onclose: ((event: CloseEvent) => void) | null = null;
  onmessage: ((event: MessageEvent) => void) | null = null;

  constructor(url: string) {
    this.url = url;
    FakeWebSocket.instances.push(this);
  }

  close() {}
}

function DataStatus() {
  const { connected } = useAppData();
  return <span>{connected ? "Connected" : "Disconnected"}</span>;
}

beforeEach(() => {
  vi.useFakeTimers();
  FakeWebSocket.instances = [];
  Object.defineProperty(globalThis, "WebSocket", {
    configurable: true,
    value: FakeWebSocket,
  });
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

it("reconnects realtime updates after the socket closes", () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <DataStatus />
    </QueryClientProvider>,
  );
  expect(FakeWebSocket.instances).toHaveLength(1);
  act(() => FakeWebSocket.instances[0].onopen?.(new Event("open")));
  expect(screen.getByText("Connected")).toBeInTheDocument();
  act(() => FakeWebSocket.instances[0].onclose?.(new CloseEvent("close")));
  expect(screen.getByText("Disconnected")).toBeInTheDocument();
  act(() => vi.advanceTimersByTime(2_000));
  expect(FakeWebSocket.instances).toHaveLength(2);
  expect(FakeWebSocket.instances[1].url).toContain("/api/realtime");
});

it("invalidates live network data when UniFi publishes a snapshot", () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const invalidate = vi.spyOn(client, "invalidateQueries");
  render(
    <QueryClientProvider client={client}>
      <DataStatus />
    </QueryClientProvider>,
  );

  act(() => {
    FakeWebSocket.instances[0].onmessage?.(
      new MessageEvent("message", { data: JSON.stringify({ type: "network_changed" }) }),
    );
  });

  expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.networkOverview });
  expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.upnpGateways });
  expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.energyOverview });
});

it("invalidates weather when a fresh forecast arrives", () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const invalidate = vi.spyOn(client, "invalidateQueries");
  render(
    <QueryClientProvider client={client}>
      <DataStatus />
    </QueryClientProvider>,
  );

  act(() => {
    FakeWebSocket.instances[0].onmessage?.(
      new MessageEvent("message", { data: JSON.stringify({ type: "weather_changed" }) }),
    );
  });

  expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.weatherRoot });
});

it("invalidates solar data when the local ephemeris advances", () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const invalidate = vi.spyOn(client, "invalidateQueries");
  render(
    <QueryClientProvider client={client}>
      <DataStatus />
    </QueryClientProvider>,
  );

  act(() => {
    FakeWebSocket.instances[0].onmessage?.(
      new MessageEvent("message", { data: JSON.stringify({ type: "sun_changed" }) }),
    );
  });

  expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.sun });
});

it("invalidates Apple media state when the controller publishes a snapshot", () => {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  const invalidate = vi.spyOn(client, "invalidateQueries");
  render(
    <QueryClientProvider client={client}>
      <DataStatus />
    </QueryClientProvider>,
  );

  act(() => {
    FakeWebSocket.instances[0].onmessage?.(
      new MessageEvent("message", { data: JSON.stringify({ type: "apple_tv_changed" }) }),
    );
  });

  expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.appleTvController });
  expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.homeShell });
});
