import { fireEvent, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import type { ButtonConfiguration } from "../types";
import { wrap } from "../test/componentTestHarness";
import ButtonConfigurationValueEditor from "./ButtonConfigurationValueEditor";

const configuration: ButtonConfiguration = {
  haptic_duration_ms: 80,
  backlight_on_color: { hue: 220, saturation: 70, brightness: 60, kelvin: 3500 },
  backlight_off_color: { hue: 220, saturation: 35, brightness: 8, kelvin: 3500 },
};

it("builds atomic haptic and backlight configuration values", async () => {
  const change = vi.fn();
  wrap(<ButtonConfigurationValueEditor configuration={configuration} onChange={change} />);
  await userEvent.click(screen.getByRole("button", { name: "Off" }));
  expect(change).toHaveBeenLastCalledWith({ ...configuration, haptic_duration_ms: 0 });
  fireEvent.change(screen.getByLabelText("Off brightness"), { target: { value: "14" } });
  expect(change).toHaveBeenLastCalledWith({
    ...configuration,
    backlight_off_color: { ...configuration.backlight_off_color, brightness: 14 },
  });
});
