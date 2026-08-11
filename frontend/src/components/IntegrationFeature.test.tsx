import { render, screen } from "@testing-library/react";
import { Radio } from "lucide-react";
import { describe, expect, it } from "vitest";
import IntegrationFeature from "./IntegrationFeature";

describe("IntegrationFeature", () => {
  it("presents a concise protocol capability", () => {
    render(<IntegrationFeature icon={Radio} label="Automatic discovery" detail="mDNS on your LAN" />);
    expect(screen.getByText("Automatic discovery")).toBeInTheDocument();
    expect(screen.getByText("mDNS on your LAN")).toBeInTheDocument();
  });
});
