use std::collections::{HashMap, HashSet};

use futures::{StreamExt, stream};
use reqwest::{Method, Url};
use serde::{Deserialize, de::DeserializeOwned};

use super::{Client, Device, Links, MAX_PAGES, SmartThingsError};

const MAX_LOCATIONS: usize = 100;
const MAX_ROOMS_PER_LOCATION: usize = 500;
const ROOM_CONCURRENCY: usize = 4;

#[derive(Debug, Clone, Default)]
pub struct DevicePlacement {
    pub location_name: Option<String>,
    pub room_name: Option<String>,
    pub location_name_current: bool,
    pub room_name_current: bool,
}

#[derive(Default)]
pub(super) struct PlacementCatalog {
    location_ids: HashSet<String>,
    location_names: HashMap<String, String>,
    room_names: HashMap<(String, String), String>,
    locations_current: bool,
    room_locations_current: HashSet<String>,
    warning: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Location {
    location_id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Room {
    room_id: String,
    location_id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct Page<T> {
    items: Vec<T>,
    #[serde(default, rename = "_links")]
    links: Links,
}

impl Client {
    pub(super) async fn placement_catalog(&self) -> PlacementCatalog {
        let locations_url = match self.root.join("v1/locations") {
            Ok(url) => url,
            Err(error) => return PlacementCatalog::failed(error.to_string()),
        };
        let locations: Vec<Location> = match self
            .paged_items(locations_url, MAX_LOCATIONS, "location")
            .await
        {
            Ok(locations) => locations,
            Err(error) => return PlacementCatalog::failed(error.to_string()),
        };
        let mut catalog = PlacementCatalog {
            locations_current: true,
            ..PlacementCatalog::default()
        };
        for location in &locations {
            catalog.location_ids.insert(location.location_id.clone());
            if let Some(name) = clean_name(&location.name) {
                catalog
                    .location_names
                    .insert(location.location_id.clone(), name);
            }
        }
        let results = stream::iter(locations.into_iter().map(|location| async move {
            let rooms = self.rooms(&location.location_id).await;
            (location.location_id, rooms)
        }))
        .buffer_unordered(ROOM_CONCURRENCY)
        .collect::<Vec<_>>()
        .await;
        for (location_id, rooms) in results {
            match rooms {
                Ok(rooms) => {
                    catalog.room_locations_current.insert(location_id.clone());
                    for room in rooms {
                        if room.location_id == location_id
                            && let Some(name) = clean_name(&room.name)
                        {
                            catalog
                                .room_names
                                .insert((location_id.clone(), room.room_id), name);
                        }
                    }
                }
                Err(error) => catalog.record_warning(error.to_string()),
            }
        }
        catalog
    }

    async fn rooms(&self, location_id: &str) -> Result<Vec<Room>, SmartThingsError> {
        let mut url = self
            .root
            .join("v1/locations")
            .map_err(|error| SmartThingsError::InvalidResponse(error.to_string()))?;
        url.path_segments_mut()
            .map_err(|()| SmartThingsError::InvalidResponse("invalid API root".into()))?
            .push(location_id)
            .push("rooms");
        self.paged_items(url, MAX_ROOMS_PER_LOCATION, "room").await
    }

    async fn paged_items<T: DeserializeOwned>(
        &self,
        first: Url,
        maximum: usize,
        kind: &str,
    ) -> Result<Vec<T>, SmartThingsError> {
        let mut next = Some(first);
        let mut items = Vec::new();
        for _ in 0..MAX_PAGES {
            let Some(url) = next.take() else {
                return Ok(items);
            };
            self.validate_page_url(&url)?;
            let page: Page<T> = self.request_url(Method::GET, url, None::<&()>).await?;
            if items.len().saturating_add(page.items.len()) > maximum {
                return Err(SmartThingsError::InvalidResponse(format!(
                    "{kind} inventory exceeded {maximum} entries"
                )));
            }
            items.extend(page.items);
            next = page
                .links
                .next
                .map(|link| {
                    Url::parse(&link.href)
                        .map_err(|error| SmartThingsError::InvalidResponse(error.to_string()))
                })
                .transpose()?;
        }
        if next.is_some() {
            return Err(SmartThingsError::InvalidResponse(format!(
                "{kind} inventory exceeded {MAX_PAGES} pages"
            )));
        }
        Ok(items)
    }
}

impl PlacementCatalog {
    fn failed(warning: String) -> Self {
        Self {
            warning: Some(warning),
            ..Self::default()
        }
    }

    fn record_warning(&mut self, warning: String) {
        if self.warning.is_none() {
            self.warning = Some(warning);
        }
    }

    pub(super) fn warning(&self) -> Option<&str> {
        self.warning.as_deref()
    }

    pub(super) fn for_device(&self, device: &Device) -> DevicePlacement {
        let Some(location_id) = device.location_id.as_deref() else {
            return DevicePlacement {
                location_name_current: true,
                room_name_current: true,
                ..DevicePlacement::default()
            };
        };
        let location_exists = self.location_ids.contains(location_id);
        let room_name = device.room_id.as_ref().and_then(|room_id| {
            self.room_names
                .get(&(location_id.to_owned(), room_id.clone()))
                .cloned()
        });
        DevicePlacement {
            location_name: self.location_names.get(location_id).cloned(),
            room_name,
            location_name_current: self.locations_current,
            room_name_current: device.room_id.is_none()
                || (self.locations_current && !location_exists)
                || self.room_locations_current.contains(location_id),
        }
    }
}

fn clean_name(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty() && value.len() <= 100).then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn device() -> Device {
        serde_json::from_value(serde_json::json!({
            "deviceId": "device-id",
            "name": "plug",
            "locationId": "location-id",
            "roomId": "room-id",
            "components": []
        }))
        .unwrap()
    }

    #[test]
    fn resolves_current_provider_names_without_changing_ids() {
        let catalog = PlacementCatalog {
            location_ids: HashSet::from(["location-id".into()]),
            location_names: HashMap::from([("location-id".into(), "Home".into())]),
            room_names: HashMap::from([(
                ("location-id".into(), "room-id".into()),
                "Kitchen".into(),
            )]),
            locations_current: true,
            room_locations_current: HashSet::from(["location-id".into()]),
            warning: None,
        };

        let placement = catalog.for_device(&device());

        assert_eq!(placement.location_name.as_deref(), Some("Home"));
        assert_eq!(placement.room_name.as_deref(), Some("Kitchen"));
        assert!(placement.location_name_current);
        assert!(placement.room_name_current);
    }

    #[test]
    fn permission_limited_catalog_marks_names_as_not_current() {
        let placement =
            PlacementCatalog::failed("permission required".into()).for_device(&device());

        assert_eq!(placement.location_name, None);
        assert_eq!(placement.room_name, None);
        assert!(!placement.location_name_current);
        assert!(!placement.room_name_current);
    }

    #[test]
    fn successful_room_inventory_clears_a_deleted_room_name() {
        let catalog = PlacementCatalog {
            location_ids: HashSet::from(["location-id".into()]),
            location_names: HashMap::from([("location-id".into(), "Home".into())]),
            locations_current: true,
            room_locations_current: HashSet::from(["location-id".into()]),
            ..PlacementCatalog::default()
        };

        let placement = catalog.for_device(&device());

        assert_eq!(placement.room_name, None);
        assert!(placement.room_name_current);
    }

    #[tokio::test]
    async fn fetches_locations_and_their_rooms_from_the_provider_api() {
        let (root, server) = fixture_server(HashMap::from([
            (
                "/v1/locations".into(),
                (
                    200,
                    r#"{"items":[{"locationId":"location-id","name":" Home "}]}"#
                        .into(),
                ),
            ),
            (
                "/v1/locations/location-id/rooms".into(),
                (
                    200,
                    r#"{"items":[{"roomId":"room-id","locationId":"location-id","name":"Kitchen"}]}"#
                        .into(),
                ),
            ),
        ]))
        .await;
        let client = Client::with_root("secret", 5, &root).unwrap();

        let catalog = client.placement_catalog().await;
        let placement = catalog.for_device(&device());

        assert_eq!(placement.location_name.as_deref(), Some("Home"));
        assert_eq!(placement.room_name.as_deref(), Some("Kitchen"));
        assert_eq!(catalog.warning(), None);
        server.await.unwrap();
    }

    async fn fixture_server(
        routes: HashMap<String, (u16, String)>,
    ) -> (String, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let root = format!("http://{}/", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            for _ in 0..routes.len() {
                let (mut socket, _) = listener.accept().await.unwrap();
                let mut request = vec![0; 8_192];
                let length = socket.read(&mut request).await.unwrap();
                let request = String::from_utf8_lossy(&request[..length]);
                let path = request
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap();
                let (status, body) = routes
                    .get(path)
                    .unwrap_or_else(|| panic!("unexpected fixture request {path}"));
                let reason = if *status == 200 { "OK" } else { "Error" };
                let response = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                socket.write_all(response.as_bytes()).await.unwrap();
            }
        });
        (root, server)
    }
}
