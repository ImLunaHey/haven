import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import MatterFabricNodeList from "./MatterFabricNodeList";

describe("MatterFabricNodeList", () => {
  it("shows friendly labels and shortened node identifiers", () => {
    render(<MatterFabricNodeList nodes={[{ node_id: "00000000DEADBEEF", fabric_id: "0000000000000001", vendor_id: 4476, product_id: 4096, label: "Office Socket" }]} />);
    expect(screen.getByText("Office Socket")).toBeInTheDocument();
    expect(screen.getByText("DEADBEEF")).toBeInTheDocument();
  });
});
