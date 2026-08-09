import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { defaultHelperDraft } from "../helperOptions";
import HelperOptionsFields from "./HelperOptionsFields";

describe("HelperOptionsFields", () => {
  it("shows and updates number constraints", async () => {
    const onChange = vi.fn();
    render(<HelperOptionsFields template="input_number" value={defaultHelperDraft()} onChange={onChange} fieldClass="field" />);
    await userEvent.clear(screen.getByLabelText("Minimum"));
    await userEvent.type(screen.getByLabelText("Minimum"), "-10");
    expect(onChange).toHaveBeenCalled();
    expect(screen.getByLabelText("Maximum")).toHaveValue(100);
  });

  it("explains stateless button behavior", () => {
    render(<HelperOptionsFields template="input_button" value={defaultHelperDraft()} onChange={vi.fn()} fieldClass="field" />);
    expect(screen.getByText(/fresh event/)).toBeInTheDocument();
  });

  it("offers real numeric capabilities to calculated helpers", async () => {
    const onChange = vi.fn();
    render(<HelperOptionsFields template="threshold" value={defaultHelperDraft()} onChange={onChange} fieldClass="field" capabilityOptions={[{ id: "temperature", label: "Lounge · Sensor · Temperature" }]} />);
    await userEvent.selectOptions(screen.getByLabelText("Helper sources"), "temperature");
    expect(onChange).toHaveBeenCalledWith(expect.objectContaining({ sourceCapabilityIds: ["temperature"] }));
    expect(screen.getByLabelText(/Above/)).toBeInTheDocument();
  });

  it("shows timer duration and controller actuator fields", () => {
    const options = [
      { id: "temperature", label: "Temperature", valueType: "number" as const, writable: false },
      { id: "heater", label: "Heater", valueType: "boolean" as const, writable: true },
    ];
    render(<HelperOptionsFields template="timer" value={{ ...defaultHelperDraft(), initialNumber: "60" }} onChange={vi.fn()} fieldClass="field" />);
    expect(screen.getByLabelText("Duration in seconds")).toHaveValue(60);
    render(<HelperOptionsFields template="generic_thermostat" value={{ ...defaultHelperDraft(), sourceCapabilityIds: ["temperature"], actuatorCapabilityId: "heater" }} onChange={vi.fn()} fieldClass="field" capabilityOptions={options} />);
    expect(screen.getByLabelText("Controlled switch")).toHaveValue("heater");
  });
});
