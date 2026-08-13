import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import ChartTooltip from "./ChartTooltip";

describe("ChartTooltip", () => {
  afterEach(cleanup);

  it("uses Haven's opaque surface for every chart tooltip", () => {
    const { container } = render(
      <ChartTooltip
        detail="Device was unavailable"
        footer="12 Aug, 10:30"
        items={[{ color: "var(--accent)", label: "Recorded", value: "22.4°C" }]}
        title="Temperature"
      />,
    );

    const tooltip = container.querySelector("[data-chart-tooltip]");
    expect(tooltip).toHaveClass("bg-[var(--surface-solid)]", "border-[var(--separator)]", "shadow-xl");
    expect(tooltip).not.toHaveClass("bg-[var(--surface)]");
    expect(screen.getByText("Device was unavailable")).toBeInTheDocument();
    expect(screen.getByText("22.4°C")).toBeInTheDocument();
  });

  it("does not render when the chart interaction is inactive", () => {
    const { container } = render(<ChartTooltip active={false} title="Temperature" />);
    expect(container).toBeEmptyDOMElement();
  });
});
