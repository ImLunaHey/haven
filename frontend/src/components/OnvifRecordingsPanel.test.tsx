import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import OnvifRecordingsPanel from "./OnvifRecordingsPanel";

describe("OnvifRecordingsPanel", () => {
  afterEach(cleanup);

  it("presents archive coverage and tracks without transport tokens", () => {
    render(<OnvifRecordingsPanel searchComplete recordings={[{ name: "Front archive", location: "Entrance", description: "Door camera", content: "Entry archive", maximum_retention_time: "P30D", earliest_recording: "2026-08-01T10:00:00Z", latest_recording: "2026-08-11T10:00:00Z", status: "recording", tracks: [{ kind: "video", description: "Main stream", data_from: null, data_to: null }, { kind: "audio", description: "Microphone", data_from: null, data_to: null }] }]} />);
    expect(screen.getByText("Front archive")).toBeInTheDocument();
    expect(screen.getByText("Recording")).toBeInTheDocument();
    expect(screen.getByText("Video")).toBeInTheDocument();
    expect(screen.getByText("Audio")).toBeInTheDocument();
    expect(screen.getByText("Keep 30 days")).toBeInTheDocument();
    expect(screen.queryByText(/front-archive/)).not.toBeInTheDocument();
  });

  it("explains an empty or incomplete camera archive quietly", () => {
    const { rerender } = render(<OnvifRecordingsPanel searchComplete recordings={[]} />);
    expect(screen.getByText("No retained recordings")).toBeInTheDocument();
    rerender(<OnvifRecordingsPanel searchComplete={false} recordings={[]} />);
    expect(screen.getByText("Partial results")).toBeInTheDocument();
  });
});
