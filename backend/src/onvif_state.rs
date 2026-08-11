use crate::{
    config::{GenericCameraTargetConfig, OnvifCameraConfig},
    domain::CameraDevice,
    integrations::onvif::{
        ImagingSnapshot, MediaProfile, MediaVersion, PtzPreset, RecordingInventory, ServiceClient,
        ServiceEndpoints,
    },
};
use reqwest::Url;
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};
use tokio::sync::RwLock;

#[derive(Clone)]
pub(crate) struct OnvifRuntimeCamera {
    pub(crate) id: String,
    pub(crate) address: String,
    pub(crate) config: OnvifCameraConfig,
    pub(crate) client: ServiceClient,
    pub(crate) information: crate::integrations::onvif::DeviceInformation,
    pub(crate) endpoints: ServiceEndpoints,
    pub(crate) media_version: MediaVersion,
    pub(crate) profile: MediaProfile,
    pub(crate) profiles: Vec<MediaProfile>,
    pub(crate) presets: Vec<PtzPreset>,
    pub(crate) imaging: Option<ImagingSnapshot>,
    pub(crate) auxiliary_commands: Vec<String>,
    pub(crate) wiper_active: Option<bool>,
    pub(crate) recording_inventory: RecordingInventory,
    pub(crate) snapshot_uri: Option<Url>,
    pub(crate) stream_uri: Option<Url>,
    pub(crate) device: CameraDevice,
}

impl OnvifRuntimeCamera {
    pub(crate) fn proxy_target(&self) -> GenericCameraTargetConfig {
        GenericCameraTargetConfig {
            id: self.config.id.clone(),
            name: self.config.name.clone(),
            snapshot_url: self
                .snapshot_uri
                .as_ref()
                .map(Url::to_string)
                .unwrap_or_default(),
            rtsp_url: self
                .stream_uri
                .as_ref()
                .map(Url::to_string)
                .unwrap_or_default(),
            username: self.config.username.clone(),
            password: self.config.password.clone(),
            digest_auth: !self.config.username.is_empty(),
            verify_tls: self.config.verify_tls,
            width: self.profile.width.unwrap_or(1280),
            height: self.profile.height.unwrap_or(720),
            fps: self.profile.frame_rate.unwrap_or(15).clamp(1, 60),
            ..GenericCameraTargetConfig::default()
        }
    }
}

#[derive(Default)]
struct Inner {
    cameras: HashMap<String, OnvifRuntimeCamera>,
    event_connected: HashSet<String>,
    status: String,
}

#[derive(Clone, Default)]
pub(crate) struct OnvifState {
    inner: Arc<RwLock<Inner>>,
}

impl OnvifState {
    pub(crate) async fn cameras(&self) -> Vec<CameraDevice> {
        let mut cameras = self
            .inner
            .read()
            .await
            .cameras
            .values()
            .map(|camera| camera.device.clone())
            .collect::<Vec<_>>();
        cameras.sort_by(|left, right| left.name.cmp(&right.name));
        cameras
    }

    pub(crate) async fn camera(&self, id: &str) -> Option<OnvifRuntimeCamera> {
        self.inner.read().await.cameras.get(id).cloned()
    }

    pub(crate) async fn upsert(&self, mut camera: OnvifRuntimeCamera) -> bool {
        let mut inner = self.inner.write().await;
        if let Some(previous) = inner.cameras.get(&camera.id)
            && camera.wiper_active.is_some()
        {
            camera.wiper_active = previous.wiper_active;
        }
        let changed = inner
            .cameras
            .get(&camera.id)
            .is_none_or(|previous| previous.device != camera.device);
        inner.cameras.insert(camera.id.clone(), camera);
        changed
    }

    pub(crate) async fn update_controls(
        &self,
        id: &str,
        imaging: Option<ImagingSnapshot>,
        wiper_active: Option<bool>,
    ) -> Option<OnvifRuntimeCamera> {
        let mut inner = self.inner.write().await;
        let camera = inner.cameras.get_mut(id)?;
        if let Some(imaging) = imaging {
            camera.imaging = Some(imaging);
        }
        if let Some(wiper_active) = wiper_active {
            camera.wiper_active = Some(wiper_active);
        }
        Some(camera.clone())
    }

    pub(crate) async fn mark_offline(&self, id: &str) -> bool {
        let mut inner = self.inner.write().await;
        let Some(camera) = inner.cameras.get_mut(id) else {
            return false;
        };
        let changed = camera.device.online;
        camera.device.online = false;
        changed
    }

    pub(crate) async fn set_event_connected(&self, id: &str, connected: bool) {
        let mut inner = self.inner.write().await;
        if connected {
            inner.event_connected.insert(id.to_owned());
        } else {
            inner.event_connected.remove(id);
        }
    }

    pub(crate) async fn event_connected(&self, id: &str) -> bool {
        self.inner.read().await.event_connected.contains(id)
    }

    pub(crate) async fn clear(&self) -> bool {
        let mut inner = self.inner.write().await;
        let changed = !inner.cameras.is_empty();
        inner.cameras.clear();
        inner.event_connected.clear();
        changed
    }

    pub(crate) async fn set_status(&self, status: &str) {
        self.inner.write().await.status = status.to_owned();
    }

    pub(crate) async fn status(&self) -> String {
        let status = self.inner.read().await.status.clone();
        if status.is_empty() {
            "disabled".into()
        } else {
            status
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{CameraChannel, CameraRecordingMode};

    fn camera(id: &str, online: bool) -> OnvifRuntimeCamera {
        let endpoint = Url::parse("http://10.0.0.20/onvif/device_service").expect("URL");
        OnvifRuntimeCamera {
            id: id.into(),
            address: id.into(),
            config: OnvifCameraConfig::default(),
            client: ServiceClient::new(&endpoint, None, true, 2).expect("client"),
            information: crate::integrations::onvif::DeviceInformation::default(),
            endpoints: ServiceEndpoints::default(),
            media_version: MediaVersion::One,
            profile: MediaProfile::default(),
            profiles: vec![],
            presets: vec![],
            imaging: None,
            auxiliary_commands: vec![],
            wiper_active: None,
            recording_inventory: RecordingInventory::default(),
            snapshot_uri: None,
            stream_uri: None,
            device: CameraDevice {
                id: id.into(),
                name: id.into(),
                model: "Camera".into(),
                integration: "onvif".into(),
                live_stream_url: None,
                online,
                recording: false,
                recording_mode: CameraRecordingMode::Never,
                motion_detection: false,
                firmware: None,
                ip_address: None,
                network_client_id: None,
                connected_to: None,
                connected_to_id: None,
                poe_power_w: None,
                has_smart_detect: false,
                has_package_camera: false,
                has_speaker: false,
                microphone_enabled: false,
                last_seen: None,
                channels: vec![CameraChannel {
                    id: 0,
                    name: "Main".into(),
                    width: 1280,
                    height: 720,
                    fps: 15,
                }],
            },
        }
    }

    #[tokio::test]
    async fn preserves_camera_inventory_when_marking_it_offline() {
        let state = OnvifState::default();
        assert!(state.upsert(camera("onvif:front", true)).await);
        assert!(state.mark_offline("onvif:front").await);
        assert!(!state.cameras().await[0].online);
    }
}
