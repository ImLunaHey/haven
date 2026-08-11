import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it, vi } from "vitest";
import { api } from "../api";
import type { IntegrationSettings } from "../types";
import AppleTvIntegrationForm from "./AppleTvIntegrationForm";

vi.mock("../api", () => ({ api: { appleTvController: vi.fn(), updateIntegrationSettings: vi.fn() } }));

const settings: IntegrationSettings["apple_tv"] = {
  enabled: false,
  python_command: ".venv-apple-tv/bin/python",
  helper_script: "helpers/apple_tv/main.py",
  storage_path: "data/apple-tv.json",
  scan_seconds: 30,
  search_seconds: 5,
};

beforeEach(() => {
  vi.mocked(api.appleTvController).mockReset().mockResolvedValue({ enabled: false, status: "disabled", detail: "Enable Apple TV to discover local Apple media devices.", devices: [] });
  vi.mocked(api.updateIntegrationSettings).mockReset().mockImplementation(async (input) => ({ config_writable: true, apple_tv: { ...settings, ...input } }) as never);
});

it("applies hot-reloadable local Apple media settings and keeps pairing in view", async () => {
  const onSaved = vi.fn();
  render(<QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false }, mutations: { retry: false } } })}><AppleTvIntegrationForm settings={settings} onCancel={vi.fn()} onSaved={onSaved} /></QueryClientProvider>);
  await userEvent.click(screen.getByRole("checkbox", { name: "Native Apple TV and HomePod" }));
  expect(await screen.findByRole("region", { name: "Apple media discovery" })).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Apply Apple TV setup" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith({ integration: "apple_tv", enabled: true, python_command: ".venv-apple-tv/bin/python", helper_script: "helpers/apple_tv/main.py", storage_path: "data/apple-tv.json", scan_seconds: 30, search_seconds: 5 }));
  expect(onSaved).not.toHaveBeenCalled();
  expect(await screen.findByText("Settings applied. Discovery and pairing stay live without a restart.")).toBeInTheDocument();
});
