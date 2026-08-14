import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { api } from "../api";
import NotificationDrawer from "./NotificationDrawer";

vi.mock("../api", () => ({
  api: {
    notifications: vi.fn(),
    readNotification: vi.fn(),
  },
}));

const notification = {
  id: "front-door",
  title: "Front door",
  message: "The front door opened",
  priority: "normal" as const,
  read: false,
  created_at: "2026-08-14T12:00:00Z",
};

function renderDrawer(open = true, onClose = vi.fn()) {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  render(
    <QueryClientProvider client={client}>
      <NotificationDrawer open={open} onClose={onClose} />
    </QueryClientProvider>,
  );
  return onClose;
}

describe("NotificationDrawer", () => {
  afterEach(cleanup);

  beforeEach(() => {
    vi.mocked(api.notifications).mockReset().mockResolvedValue([notification]);
    vi.mocked(api.readNotification).mockReset().mockResolvedValue();
  });

  it("does not request notifications while closed", () => {
    renderDrawer(false);
    expect(api.notifications).not.toHaveBeenCalled();
    expect(screen.queryByRole("complementary", { name: "Notifications" })).not.toBeInTheDocument();
  });

  it("loads notifications and marks one as read", async () => {
    renderDrawer();
    await userEvent.click(await screen.findByRole("button", { name: /Front door/ }));
    expect(api.readNotification).toHaveBeenCalledWith("front-door");
  });

  it("closes from the backdrop", async () => {
    const onClose = renderDrawer();
    const closeButtons = await screen.findAllByRole("button", { name: "Close notifications" });
    await userEvent.click(closeButtons[0]);
    expect(onClose).toHaveBeenCalledOnce();
  });
});
