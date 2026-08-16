use axum::http::Method;
use lucid_auth::Principal;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AccessRole {
    Owner,
    Member,
    Viewer,
    Guest,
}

impl AccessRole {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "owner" => Some(Self::Owner),
            "member" => Some(Self::Member),
            "viewer" => Some(Self::Viewer),
            "guest" => Some(Self::Guest),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HavenPermission {
    HomeRead,
    DevicesRead,
    DevicesControl,
    AutomationsRead,
    AutomationsControl,
    HouseholdRead,
    HouseholdManage,
    MediaRead,
    MediaControl,
    CamerasRead,
    CamerasControl,
    IntegrationsRead,
    IntegrationsManage,
    SystemManage,
}

impl HavenPermission {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::HomeRead => "home:read",
            Self::DevicesRead => "devices:read",
            Self::DevicesControl => "devices:control",
            Self::AutomationsRead => "automations:read",
            Self::AutomationsControl => "automations:control",
            Self::HouseholdRead => "household:read",
            Self::HouseholdManage => "household:manage",
            Self::MediaRead => "media:read",
            Self::MediaControl => "media:control",
            Self::CamerasRead => "cameras:read",
            Self::CamerasControl => "cameras:control",
            Self::IntegrationsRead => "integrations:read",
            Self::IntegrationsManage => "integrations:manage",
            Self::SystemManage => "system:manage",
        }
    }

    const fn is_read(self) -> bool {
        matches!(
            self,
            Self::HomeRead
                | Self::DevicesRead
                | Self::AutomationsRead
                | Self::HouseholdRead
                | Self::MediaRead
                | Self::CamerasRead
                | Self::IntegrationsRead
        )
    }
}

pub(crate) fn authorize(principal: &Principal, method: &Method, path: &str) -> bool {
    let Some(role) = AccessRole::parse(&principal.role) else {
        return false;
    };
    let permission = permission_for_request(method, path);
    match role {
        AccessRole::Owner => true,
        AccessRole::Member => permission != HavenPermission::SystemManage,
        AccessRole::Viewer => permission.is_read() && !is_sensitive_export(path),
        AccessRole::Guest if principal.guest_grant_id.is_none() => {
            permission.is_read() && !is_sensitive_export(path)
        }
        AccessRole::Guest => {
            permission != HavenPermission::SystemManage
                && principal
                    .permissions
                    .iter()
                    .any(|granted| granted == permission.as_str())
                && resource_scope_allows(&principal.resource_scopes, path)
        }
    }
}

pub(crate) fn permission_for_request(method: &Method, path: &str) -> HavenPermission {
    if owner_only(method, path) {
        return HavenPermission::SystemManage;
    }
    let read = matches!(method, &Method::GET | &Method::HEAD | &Method::OPTIONS);
    if path.starts_with("/api/cameras") || path.starts_with("/api/camera-events") {
        return if read {
            HavenPermission::CamerasRead
        } else {
            HavenPermission::CamerasControl
        };
    }
    if path.starts_with("/api/media") {
        return if read {
            HavenPermission::MediaRead
        } else {
            HavenPermission::MediaControl
        };
    }
    if path.starts_with("/api/devices")
        || path.starts_with("/api/rooms")
        || path.starts_with("/api/areas")
        || path.starts_with("/api/virtual-devices")
        || path.starts_with("/api/certifications")
    {
        return if read {
            HavenPermission::DevicesRead
        } else {
            HavenPermission::DevicesControl
        };
    }
    if path.starts_with("/api/scenes")
        || path.starts_with("/api/automations")
        || path.starts_with("/api/automation-packs")
    {
        return if read {
            HavenPermission::AutomationsRead
        } else {
            HavenPermission::AutomationsControl
        };
    }
    if household_path(path) {
        return if read {
            HavenPermission::HouseholdRead
        } else {
            HavenPermission::HouseholdManage
        };
    }
    if path.starts_with("/api/integrations") {
        return if read {
            HavenPermission::IntegrationsRead
        } else {
            HavenPermission::IntegrationsManage
        };
    }
    HavenPermission::HomeRead
}

pub(crate) fn owner_only(method: &Method, path: &str) -> bool {
    method == Method::DELETE
        || path == "/api/backups/restore"
        || path == "/api/integrations/settings"
        || (method != Method::GET && path.starts_with("/api/notifications/"))
        || path == "/api/integrations/zigbee/network"
        || path == "/api/integrations/zigbee/backup/export"
        || (method == Method::POST && path == "/api/integrations/matter/commissioning")
        || (method == Method::POST && path == "/api/integrations/zigbee/backup")
        || (method != Method::GET && path.starts_with("/api/integrations/zwave"))
        || (method != Method::GET && path.starts_with("/api/integrations/apple-tv"))
        || (method != Method::GET && path.starts_with("/api/integrations/nuki"))
        || (method != Method::GET && path.starts_with("/api/integrations/bosch-shc"))
        || is_sensitive_export(path)
        || (method == Method::POST && path.ends_with("/firmware"))
        || path.ends_with("/control-policy")
        || path.ends_with("/protected-command")
        || path.ends_with("/recording")
        || (method != Method::GET && path.starts_with("/api/network/upnp-gateways"))
}

fn household_path(path: &str) -> bool {
    [
        "/api/notifications",
        "/api/activity",
        "/api/context",
        "/api/calendar",
        "/api/todos",
        "/api/conversation",
        "/api/weather",
        "/api/schedules",
    ]
    .iter()
    .any(|prefix| path.starts_with(prefix))
}

fn is_sensitive_export(path: &str) -> bool {
    path == "/api/integrations/zwave/backup/export"
}

fn resource_scope_allows(scopes: &[String], path: &str) -> bool {
    if scopes.is_empty() {
        return true;
    }
    requested_resource(path).is_some_and(|resource| scopes.iter().any(|scope| scope == &resource))
}

fn requested_resource(path: &str) -> Option<String> {
    let mut segments = path.trim_matches('/').split('/');
    if segments.next()? != "api" {
        return None;
    }
    let kind = match segments.next()? {
        "devices" => "device",
        "rooms" => "room",
        "areas" => "area",
        "cameras" => "camera",
        "scenes" => "scene",
        "automations" => "automation",
        "media" => "media",
        _ => return None,
    };
    let id = segments.next()?;
    if id.is_empty() {
        return None;
    }
    Some(format!("{kind}:{id}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, Utc};
    use lucid_auth::Assurance;
    use uuid::Uuid;

    fn principal(role: &str, permissions: &[&str], scopes: &[&str]) -> Principal {
        Principal {
            actor_id: Uuid::new_v4(),
            subject_id: Uuid::new_v4(),
            session_id: Uuid::new_v4(),
            role: role.into(),
            assurance: Assurance::Password,
            guest_grant_id: (role == "guest" && !permissions.is_empty()).then(Uuid::new_v4),
            permissions: permissions.iter().map(|value| (*value).into()).collect(),
            resource_scopes: scopes.iter().map(|value| (*value).into()).collect(),
            must_change_password: false,
            authenticated_at: Utc::now(),
            expires_at: Utc::now() + Duration::hours(1),
        }
    }

    #[test]
    fn role_matrix_preserves_owner_member_and_viewer_boundaries() {
        assert!(authorize(
            &principal("owner", &[], &[]),
            &Method::DELETE,
            "/api/automations/1"
        ));
        assert!(authorize(
            &principal("member", &[], &[]),
            &Method::POST,
            "/api/scenes/1/activate"
        ));
        assert!(!authorize(
            &principal("member", &[], &[]),
            &Method::POST,
            "/api/backups/restore"
        ));
        assert!(authorize(
            &principal("viewer", &[], &[]),
            &Method::GET,
            "/api/home"
        ));
        assert!(!authorize(
            &principal("viewer", &[], &[]),
            &Method::POST,
            "/api/context/mode"
        ));
    }

    #[test]
    fn scoped_guests_need_both_the_capability_and_exact_resource() {
        let guest = principal("guest", &["devices:control"], &["device:kitchen-light"]);
        assert!(authorize(
            &guest,
            &Method::POST,
            "/api/devices/kitchen-light/capabilities/power"
        ));
        assert!(!authorize(
            &guest,
            &Method::POST,
            "/api/devices/bedroom-light/capabilities/power"
        ));
        assert!(!authorize(
            &guest,
            &Method::GET,
            "/api/devices/kitchen-light"
        ));
        assert!(!authorize(&guest, &Method::GET, "/api/devices"));
    }

    #[test]
    fn guests_can_never_receive_system_management() {
        let guest = principal("guest", &["system:manage"], &[]);
        assert!(!authorize(&guest, &Method::POST, "/api/backups/restore"));
    }
}
