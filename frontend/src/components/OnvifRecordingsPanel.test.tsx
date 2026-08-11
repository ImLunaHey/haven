import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import userEvent from "@testing-library/user-event";
import OnvifRecordingsPanel from "./OnvifRecordingsPanel";

describe("OnvifRecordingsPanel", () => {
  afterEach(cleanup);

  it("presents archive coverage and tracks without transport tokens", () => {
    render(<OnvifRecordingsPanel cameraId="onvif:front" replaySupported={false} searchComplete recordings={[{ id: "opaque-id", name: "Front archive", location: "Entrance", description: "Door camera", content: "Entry archive", maximum_retention_time: "P30D", earliest_recording: "2026-08-01T10:00:00Z", latest_recording: "2026-08-11T10:00:00Z", status: "recording", tracks: [{ kind: "video", description: "Main stream", data_from: null, data_to: null }, { kind: "audio", description: "Microphone", data_from: null, data_to: null }] }]} />);
    expect(screen.getByText("Front archive")).toBeInTheDocument();
    expect(screen.getByText("Recording")).toBeInTheDocument();
    expect(screen.getByText("Video")).toBeInTheDocument();
    expect(screen.getByText("Audio")).toBeInTheDocument();
    expect(screen.getByText("Keep 30 days")).toBeInTheDocument();
    expect(screen.queryByText(/front-archive/)).not.toBeInTheDocument();
  });

  it("starts and stops private recording replay", async () => {
    render(<OnvifRecordingsPanel cameraId="onvif:front" replaySupported searchComplete recordings={[{ id: "opaque-id", name: "Front archive", location: null, description: null, content: null, maximum_retention_time: null, earliest_recording: null, latest_recording: null, status: "stopped", tracks: [] }]} />);
    await userEvent.click(screen.getByRole("button", { name: "Replay Front archive" }));
    const replay = screen.getByAltText("Front archive recorded replay");
    expect(replay).toHaveAttribute("src", "/api/cameras/onvif%3Afront/onvif/recordings/opaque-id/stream");
    await userEvent.click(screen.getByRole("button", { name: "Stop Front archive" }));
    expect(screen.queryByAltText("Front archive recorded replay")).not.toBeInTheDocument();
  });

  it("explains an empty or incomplete camera archive quietly", () => {
    const { rerender } = render(<OnvifRecordingsPanel cameraId="onvif:front" replaySupported={false} searchComplete recordings={[]} />);
    expect(screen.getByText("No retained recordings")).toBeInTheDocument();
    rerender(<OnvifRecordingsPanel cameraId="onvif:front" replaySupported={false} searchComplete={false} recordings={[]} />);
    expect(screen.getByText("Partial results")).toBeInTheDocument();
  });
});
