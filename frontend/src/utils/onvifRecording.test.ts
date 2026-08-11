import { describe, expect, it } from "vitest";
import { recordingDate, recordingRetention, recordingStatusLabel, recordingTrackLabel } from "./onvifRecording";

describe("ONVIF recording formatting", () => {
  it("turns protocol values into calm consumer labels", () => {
    expect(recordingStatusLabel("stopped")).toBe("Retained");
    expect(recordingTrackLabel("metadata")).toBe("Metadata");
    expect(recordingRetention("P30D")).toBe("30 days");
    expect(recordingRetention("PT0S")).toBe("Unlimited");
  });

  it("rejects invalid dates without leaking them into the interface", () => {
    expect(recordingDate("not-a-date")).toBeNull();
    expect(recordingDate(null)).toBeNull();
  });
});
