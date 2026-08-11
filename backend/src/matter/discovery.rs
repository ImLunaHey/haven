use std::{collections::HashMap, time::Duration};

use chrono::{TimeDelta, Utc};
use mdns_sd::{ResolvedService, ServiceDaemon, ServiceEvent};

use super::{MatterCommissionableNode, MatterService, MatterServiceError};

const COMMISSIONABLE_SERVICE: &str = "_matterc._udp.local.";

impl MatterService {
    pub async fn discover(&self) -> Result<Vec<MatterCommissionableNode>, MatterServiceError> {
        let config = self.active_config.read().await.clone();
        if !config.enabled {
            return Err(MatterServiceError::ControllerUnavailable);
        }
        scan(Duration::from_secs(config.discovery_seconds)).await
    }
}

async fn scan(duration: Duration) -> Result<Vec<MatterCommissionableNode>, MatterServiceError> {
    let daemon =
        ServiceDaemon::new().map_err(|error| MatterServiceError::Discovery(error.to_string()))?;
    let receiver = daemon
        .browse(COMMISSIONABLE_SERVICE)
        .map_err(|error| MatterServiceError::Discovery(error.to_string()))?;
    let deadline = tokio::time::Instant::now() + duration;
    let mut discovered = HashMap::new();

    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            break;
        }
        match tokio::time::timeout(remaining, receiver.recv_async()).await {
            Ok(Ok(ServiceEvent::ServiceResolved(service))) => {
                if let Some(candidate) = candidate_from_service(&service, duration) {
                    discovered.insert(candidate.id.clone(), candidate);
                }
            }
            Ok(Ok(_)) => {}
            Ok(Err(error)) => {
                let _ = daemon.stop_browse(COMMISSIONABLE_SERVICE);
                let _ = daemon.shutdown();
                return Err(MatterServiceError::Discovery(error.to_string()));
            }
            Err(_) => break,
        }
    }

    let _ = daemon.stop_browse(COMMISSIONABLE_SERVICE);
    let _ = daemon.shutdown();
    let mut candidates = discovered.into_values().collect::<Vec<_>>();
    candidates.sort_by(|left, right| left.name.cmp(&right.name).then(left.id.cmp(&right.id)));
    Ok(candidates)
}

fn candidate_from_service(
    service: &ResolvedService,
    discovery_window: Duration,
) -> Option<MatterCommissionableNode> {
    let commissioning_mode = property_number::<u8>(service, "CM").unwrap_or(1);
    if commissioning_mode == 0 {
        return None;
    }
    let discriminator = property_number::<u16>(service, "D")?;
    let (vendor_id, product_id) = vendor_product(service.get_property_val_str("VP"));
    let discovered_at = Utc::now();
    let expiry_seconds = i64::try_from(discovery_window.as_secs().max(30)).unwrap_or(30);
    let mut addresses = service
        .get_addresses()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    addresses.sort();
    Some(MatterCommissionableNode {
        id: service.get_fullname().to_owned(),
        name: service
            .get_property_val_str("DN")
            .filter(|name| !name.trim().is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| instance_name(service.get_fullname())),
        discriminator,
        vendor_id,
        product_id,
        device_type: property_number(service, "DT"),
        commissioning_mode,
        addresses,
        port: service.get_port(),
        discovered_at,
        expires_at: discovered_at + TimeDelta::seconds(expiry_seconds),
    })
}

fn property_number<T>(service: &ResolvedService, key: &str) -> Option<T>
where
    T: std::str::FromStr,
{
    service.get_property_val_str(key)?.trim().parse().ok()
}

fn vendor_product(value: Option<&str>) -> (Option<u16>, Option<u16>) {
    let Some((vendor, product)) = value.and_then(|value| value.split_once('+')) else {
        return (None, None);
    };
    (vendor.trim().parse().ok(), product.trim().parse().ok())
}

fn instance_name(fullname: &str) -> String {
    fullname
        .strip_suffix(COMMISSIONABLE_SERVICE)
        .unwrap_or(fullname)
        .trim_end_matches('.')
        .replace("\\.", ".")
}

#[cfg(test)]
mod tests {
    use super::*;
    use mdns_sd::ServiceInfo;

    fn resolved(properties: &[(&str, &str)]) -> ResolvedService {
        ServiceInfo::new(
            COMMISSIONABLE_SERVICE,
            "A1B2C3",
            "matter-device.local.",
            "192.168.1.20,fd00::20",
            5540,
            properties,
        )
        .expect("valid service")
        .as_resolved_service()
    }

    #[test]
    fn translates_matter_txt_records_to_typed_candidates() {
        let candidate = candidate_from_service(
            &resolved(&[
                ("D", "3840"),
                ("VP", "4476+4096"),
                ("CM", "2"),
                ("DT", "266"),
                ("DN", "Office Socket"),
            ]),
            Duration::from_secs(5),
        )
        .expect("commissionable candidate");
        assert_eq!(candidate.name, "Office Socket");
        assert_eq!(candidate.discriminator, 3840);
        assert_eq!(candidate.vendor_id, Some(4476));
        assert_eq!(candidate.product_id, Some(4096));
        assert_eq!(candidate.device_type, Some(266));
        assert_eq!(candidate.port, 5540);
        assert_eq!(candidate.addresses.len(), 2);
        assert!(candidate.expires_at > candidate.discovered_at);
    }

    #[test]
    fn ignores_devices_whose_commissioning_window_is_closed() {
        assert!(
            candidate_from_service(
                &resolved(&[("D", "3840"), ("CM", "0")]),
                Duration::from_secs(5),
            )
            .is_none()
        );
    }

    #[test]
    fn requires_a_valid_discriminator() {
        assert!(
            candidate_from_service(
                &resolved(&[("D", "not-a-number"), ("CM", "1")]),
                Duration::from_secs(5),
            )
            .is_none()
        );
    }

    #[test]
    fn parses_vendor_and_product_together() {
        assert_eq!(vendor_product(Some("4476+4096")), (Some(4476), Some(4096)));
        assert_eq!(vendor_product(Some("4476")), (None, None));
        assert_eq!(vendor_product(None), (None, None));
    }
}
