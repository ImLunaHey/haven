import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import GithubIntegrationForm from "./GithubIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));
afterEach(cleanup);

test("enables public repository monitoring without sending a token", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><GithubIntegrationForm settings={{ enabled: false, owner: "", repository: "", token_configured: false, poll_seconds: 600 }} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);
  await userEvent.click(screen.getByRole("checkbox", { name: "Monitor a GitHub repository" }));
  await userEvent.type(screen.getByRole("textbox", { name: "GitHub account" }), "ImLunaHey");
  await userEvent.type(screen.getByRole("textbox", { name: "GitHub repository" }), "nixos-configs.git");
  await userEvent.click(screen.getByRole("button", { name: "Save repository monitoring" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "github", enabled: true, owner: "ImLunaHey", repository: "nixos-configs", token: null, poll_seconds: 600 }));
});

test("can explicitly remove a stored private token", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><GithubIntegrationForm settings={{ enabled: true, owner: "ImLunaHey", repository: "private", token_configured: true, poll_seconds: 600 }} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);
  await userEvent.click(screen.getByRole("checkbox", { name: "Remove stored GitHub token" }));
  await userEvent.click(screen.getByRole("button", { name: "Save repository monitoring" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({ integration: "github", token: "" })));
});
