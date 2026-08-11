import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import OnvifImagingSlider from "./OnvifImagingSlider";

describe("OnvifImagingSlider", () => {
  afterEach(cleanup);

  it("keeps drag state local and commits the final camera value", () => {
    const onCommit = vi.fn();
    render(<OnvifImagingSlider disabled={false} label="Brightness" onCommit={onCommit} range={{ value: 40, minimum: 0, maximum: 100 }} />);
    const slider = screen.getByRole("slider", { name: "Brightness" });
    fireEvent.change(slider, { target: { value: "62" } });
    expect(screen.getByText("62")).toBeInTheDocument();
    expect(onCommit).not.toHaveBeenCalled();
    fireEvent.blur(slider);
    expect(onCommit).toHaveBeenCalledWith(62);
  });
});
