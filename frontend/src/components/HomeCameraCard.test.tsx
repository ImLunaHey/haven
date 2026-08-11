import "../test/componentTestHarness";
import { screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { api } from "../api";
import { protectCamera, wrap } from "../test/componentTestHarness";
import HomeCameraCard from "./HomeCameraCard";

it("shows the first live camera and links to the camera experience", async () => {
  wrap(<HomeCameraCard />);

  const link = await screen.findByRole("link", { name: "Open Balcony camera" });
  expect(link).toHaveAttribute("href", "/cameras");
  expect(screen.getByText(protectCamera.name)).toBeInTheDocument();
  expect(screen.getByText("1/1 online")).toBeInTheDocument();
  expect(screen.getByRole("img", { name: `${protectCamera.name} live preview` })).toBeInTheDocument();
});

it("stays out of the home view when no cameras are configured", async () => {
  vi.mocked(api.cameras).mockResolvedValueOnce([]);
  const { container } = wrap(<HomeCameraCard />);

  await vi.waitFor(() => expect(api.cameras).toHaveBeenCalled());
  expect(container).toBeEmptyDOMElement();
});
