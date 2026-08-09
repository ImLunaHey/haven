import { render, screen } from "@testing-library/react";
import { Sun } from "lucide-react";
import { describe, expect, it } from "vitest";
import EnergySourceCard from "./EnergySourceCard";

describe("EnergySourceCard", () => {
  it("shows a source reading and supporting state", () => {
    render(<EnergySourceCard icon={<Sun />} label="Solar" value="1.42 kW" detail="Generating now" tone="solar" />);
    expect(screen.getByText("Solar")).toBeInTheDocument();
    expect(screen.getByText("1.42 kW")).toBeInTheDocument();
    expect(screen.getByText("Generating now")).toBeInTheDocument();
  });
});
