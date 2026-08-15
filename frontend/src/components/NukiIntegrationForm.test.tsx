import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import NukiIntegrationForm from "./NukiIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn(), discoverNukiBridges: vi.fn(), authorizeNukiBridge: vi.fn() } }));
afterEach(cleanup);

const renderForm = () => render(
  <QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}>
    <NukiIntegrationForm settings={{ enabled: false, poll_seconds: 30, timeout_seconds: 10, bridges: [] }} onCancel={vi.fn()} onSaved={vi.fn()} />
  </QueryClientProvider>,
);

test("adds and saves a credentialed local bridge", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  renderForm();
  await userEvent.click(screen.getByRole("button", { name: "Add bridge" }));
  await userEvent.clear(screen.getByLabelText("Nuki Bridge 1 name"));
  await userEvent.type(screen.getByLabelText("Nuki Bridge 1 name"), "Hall bridge");
  await userEvent.clear(screen.getByLabelText("Nuki Bridge 1 origin"));
  await userEvent.type(screen.getByLabelText("Nuki Bridge 1 origin"), "http://192.168.1.50:8080");
  await userEvent.type(screen.getByLabelText("Nuki Bridge 1 token"), "private-token");
  await userEvent.click(screen.getByRole("checkbox", { name: "Direct Nuki Bridge access" }));
  await userEvent.click(screen.getByRole("button", { name: "Save Nuki setup" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({
    integration: "nuki",
    enabled: true,
    bridges: [expect.objectContaining({ name: "Hall bridge", host: "http://192.168.1.50:8080", token: "private-token" })],
  })));
});

test("requires a callback secret when a callback URL is entered", async () => {
  renderForm();
  await userEvent.click(screen.getByRole("button", { name: "Add bridge" }));
  await userEvent.clear(screen.getByLabelText("Nuki Bridge 1 origin"));
  await userEvent.type(screen.getByLabelText("Nuki Bridge 1 origin"), "http://192.168.1.50:8080");
  await userEvent.type(screen.getByLabelText("Nuki Bridge 1 token"), "private-token");
  await userEvent.click(screen.getByText("Immediate state callbacks"));
  await userEvent.type(screen.getByLabelText("Nuki Bridge 1 callback URL"), "http://haven.local:8080/api/integrations/nuki/callback/nuki-1/short");
  expect(screen.getByRole("button", { name: "Save Nuki setup" })).toBeDisabled();
});

test("adds an officially discovered bridge and completes button authorization", async () => {
  vi.mocked(api.discoverNukiBridges).mockResolvedValue([{ id: "nuki-42", name: "Nuki Bridge 42", host: "http://192.168.1.42:8080" }]);
  vi.mocked(api.authorizeNukiBridge).mockResolvedValue({ token: "authorized-token" });
  renderForm();
  await userEvent.click(screen.getByRole("button", { name: "Find bridges" }));
  await userEvent.click(await screen.findByRole("button", { name: "Add Nuki Bridge 42" }));
  await userEvent.click(screen.getByRole("button", { name: "Authorize" }));
  await waitFor(() => expect(api.authorizeNukiBridge).toHaveBeenCalledWith({ host: "http://192.168.1.42:8080" }));
  expect(await screen.findByRole("button", { name: "Authorized" })).toBeInTheDocument();
});
