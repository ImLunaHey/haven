import type {
  CameraDevice,
  CameraEvent,
  CameraRecordingInput,
  OnvifCameraCandidate,
  OnvifCameraDetails,
  OnvifImagingInput,
  OnvifPtzInput,
  ProtectDiagnostics,
} from "../types";
import { request, requestStatus } from "./request";

export const camerasApi = {
  cameras: () => request<CameraDevice[]>("/api/cameras"),
  onvifCameraDetails: (id: string) =>
    request<OnvifCameraDetails>(`/api/cameras/${encodeURIComponent(id)}/onvif`),
  onvifPtz: (id: string, input: OnvifPtzInput) =>
    requestStatus(`/api/cameras/${encodeURIComponent(id)}/onvif/ptz`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  updateOnvifImaging: (id: string, input: OnvifImagingInput) =>
    requestStatus(`/api/cameras/${encodeURIComponent(id)}/onvif/imaging`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  discoverOnvifCameras: () =>
    request<OnvifCameraCandidate[]>("/api/integrations/onvif/discover"),
  protectDiagnostics: () =>
    request<ProtectDiagnostics>("/api/integrations/unifi-protect/diagnostics"),
  updateCameraRecording: (id: string, input: CameraRecordingInput) =>
    requestStatus(`/api/cameras/${id}/recording`, {
      method: "PUT",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(input),
    }),
  cameraEvents: (cameraId?: string, limit = 100) => {
    const params = new URLSearchParams({ limit: String(limit) });
    if (cameraId) params.set("camera_id", cameraId);
    return request<CameraEvent[]>(`/api/camera-events?${params}`);
  },
};
