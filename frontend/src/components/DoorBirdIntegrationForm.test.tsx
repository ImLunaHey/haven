import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";
import { api } from "../api";
import DoorBirdIntegrationForm from "./DoorBirdIntegrationForm";

vi.mock("../api", () => ({ api: { updateIntegrationSettings: vi.fn() } }));
afterEach(cleanup);
const renderForm = () => render(<QueryClientProvider client={new QueryClient({ defaultOptions: { mutations: { retry: false } } })}><DoorBirdIntegrationForm settings={{ enabled: false, poll_seconds: 30, timeout_seconds: 10, devices: [] }} onCancel={vi.fn()} onSaved={vi.fn()} /></QueryClientProvider>);

test("adds and saves a credentialed local door station", async () => {
  vi.mocked(api.updateIntegrationSettings).mockResolvedValue({} as never);
  renderForm();
  await userEvent.click(screen.getByRole("button", { name: "Add device" }));
  await userEvent.clear(screen.getByLabelText("DoorBird 1 name")); await userEvent.type(screen.getByLabelText("DoorBird 1 name"), "Front door");
  await userEvent.clear(screen.getByLabelText("DoorBird 1 origin")); await userEvent.type(screen.getByLabelText("DoorBird 1 origin"), "http://doorbird.local");
  await userEvent.type(screen.getByLabelText("DoorBird 1 username"), "haven");
  await userEvent.type(screen.getByLabelText("DoorBird 1 password"), "private");
  await userEvent.click(screen.getByRole("checkbox", { name: "Direct DoorBird door stations" }));
  await userEvent.click(screen.getByRole("button", { name: "Save DoorBird setup" }));
  await waitFor(() => expect(api.updateIntegrationSettings).toHaveBeenCalledWith(expect.objectContaining({ integration: "doorbird", enabled: true, devices: [expect.objectContaining({ name: "Front door", host: "http://doorbird.local", username: "haven", password: "private" })] })));
});
