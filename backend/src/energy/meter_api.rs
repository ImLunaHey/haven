use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use crate::{
    AppState,
    config::{Config, EnergyMeterLinkConfig, EnergyMeterSetupConfig},
    domain::{
        CapabilityKind, EnergyMeterCandidate, EnergyMeterLink, EnergyMeterSetup,
        EnergyMeterTopology, EnergyRole, UpdateEnergyMeterLinksInput, UpdateEnergyMeterSetupInput,
    },
};

use super::{build_energy_overview_with_poe, capability_number, meter_quality, power_in_watts};

type ApiError = (StatusCode, String);

pub(crate) async fn get(State(state): State<AppState>) -> Json<EnergyMeterTopology> {
    Json(snapshot(&state).await)
}

pub(crate) async fn update(
    State(state): State<AppState>,
    Json(input): Json<UpdateEnergyMeterLinksInput>,
) -> Result<Json<EnergyMeterTopology>, ApiError> {
    let _guard = state.config_write_lock.lock().await;
    let path = state
        .config_path
        .as_ref()
        .map(|path| path.as_ref().clone())
        .ok_or_else(|| {
            (
                StatusCode::CONFLICT,
                "Haven was started without a config file; create haven.toml before changing meter hierarchy."
                    .into(),
            )
        })?;
    validate_devices(&state, &input.links).await?;
    let mut next = (*state.config.load_full()).clone();
    let previous_links = next.energy.meter_links.clone();
    next.energy.meter_links = input
        .links
        .into_iter()
        .map(|link| EnergyMeterLinkConfig {
            parent_device_id: link.parent_device_id,
            child_device_id: link.child_device_id,
        })
        .collect::<Vec<_>>();
    let saved = save(next, path).await?;
    record_topology_changes(
        state.pool.as_ref(),
        &previous_links,
        &saved.energy.meter_links,
    )
    .await;
    state.config.store(Arc::new(saved));
    Ok(Json(snapshot(&state).await))
}

pub(crate) async fn setup(
    State(state): State<AppState>,
    Path(device_id): Path<uuid::Uuid>,
    Json(input): Json<UpdateEnergyMeterSetupInput>,
) -> Result<Json<EnergyMeterTopology>, ApiError> {
    let _guard = state.config_write_lock.lock().await;
    let path = config_path(&state)?;
    let room_name = validate_meter(&state, device_id).await?;
    if input.parent_device_id == Some(device_id) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "A meter cannot be its own parent.".into(),
        ));
    }
    if let Some(parent) = input.parent_device_id {
        validate_meter(&state, parent).await?;
    }
    let label = normalized_label(input.label)?;
    let mut next = (*state.config.load_full()).clone();
    let previous_links = next.energy.meter_links.clone();
    next.energy
        .meter_setups
        .retain(|setup| setup.device_id != device_id);
    next.energy.meter_setups.push(EnergyMeterSetupConfig {
        device_id,
        placement: input.placement,
        label: label.clone(),
    });
    next.energy
        .meter_links
        .retain(|link| link.child_device_id != device_id);
    if let Some(parent_device_id) = input.parent_device_id {
        next.energy.meter_links.push(EnergyMeterLinkConfig {
            parent_device_id,
            child_device_id: device_id,
        });
    }
    let saved = save(next, path).await?;
    record_topology_changes(
        state.pool.as_ref(),
        &previous_links,
        &saved.energy.meter_links,
    )
    .await;
    record_setup_change(
        state.pool.as_ref(),
        device_id,
        input.placement,
        label.as_deref(),
        input.parent_device_id,
        &room_name,
    )
    .await;
    state.config.store(Arc::new(saved));
    Ok(Json(snapshot(&state).await))
}

fn config_path(state: &AppState) -> Result<std::path::PathBuf, ApiError> {
    state
        .config_path
        .as_ref()
        .map(|path| path.as_ref().clone())
        .ok_or_else(|| {
            (
                StatusCode::CONFLICT,
                "Haven was started without a config file; create haven.toml before setting up meters."
                    .into(),
            )
        })
}

fn normalized_label(label: Option<String>) -> Result<Option<String>, ApiError> {
    let label = label
        .map(|label| label.trim().to_owned())
        .filter(|label| !label.is_empty());
    if label.as_ref().is_some_and(|label| label.len() > 120) {
        Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Meter labels must be 120 characters or fewer.".into(),
        ))
    } else {
        Ok(label)
    }
}

async fn validate_meter(state: &AppState, device_id: uuid::Uuid) -> Result<String, ApiError> {
    state
        .home
        .read()
        .await
        .rooms
        .iter()
        .find_map(|room| {
            room.devices
                .iter()
                .find(|device| {
                    device.id == device_id
                        && device.metadata.energy_role.unwrap_or(EnergyRole::Load)
                            == EnergyRole::Load
                        && capability_number(device, CapabilityKind::Power).is_some()
                })
                .map(|_| room.name.clone())
        })
        .ok_or((
            StatusCode::NOT_FOUND,
            "That power meter is no longer available.".into(),
        ))
}

async fn record_setup_change(
    pool: Option<&sqlx::PgPool>,
    device_id: uuid::Uuid,
    placement: crate::domain::EnergyMeterPlacement,
    label: Option<&str>,
    parent_device_id: Option<uuid::Uuid>,
    room_name: &str,
) {
    let Some(pool) = pool else { return };
    if let Err(error) = sqlx::query("INSERT INTO energy_meter_setup_history (device_id, placement, label, parent_device_id, room_name) VALUES ($1, $2, $3, $4, $5)")
        .bind(device_id)
        .bind(placement.as_database_value())
        .bind(label)
        .bind(parent_device_id)
        .bind(room_name)
        .execute(pool)
        .await
    {
        tracing::warn!(%error, %device_id, "meter setup history persistence failed");
    }
}

async fn record_topology_changes(
    pool: Option<&sqlx::PgPool>,
    previous: &[EnergyMeterLinkConfig],
    next: &[EnergyMeterLinkConfig],
) {
    let Some(pool) = pool else { return };
    for (child, parent) in changed_relationships(previous, next) {
        if let Err(error) = sqlx::query("INSERT INTO energy_meter_topology_history (child_device_id, parent_device_id) VALUES ($1, $2)")
            .bind(child).bind(parent).execute(pool).await
        {
            tracing::warn!(%error, %child, "meter topology history persistence failed");
        }
    }
}

fn changed_relationships(
    previous: &[EnergyMeterLinkConfig],
    next: &[EnergyMeterLinkConfig],
) -> Vec<(uuid::Uuid, Option<uuid::Uuid>)> {
    let previous = previous
        .iter()
        .map(|link| (link.child_device_id, link.parent_device_id))
        .collect::<HashMap<_, _>>();
    let next = next
        .iter()
        .map(|link| (link.child_device_id, link.parent_device_id))
        .collect::<HashMap<_, _>>();
    previous
        .keys()
        .chain(next.keys())
        .copied()
        .collect::<HashSet<_>>()
        .into_iter()
        .filter(|child| previous.get(child) != next.get(child))
        .map(|child| (child, next.get(&child).copied()))
        .collect()
}

async fn snapshot(state: &AppState) -> EnergyMeterTopology {
    let home = state.home.read().await.clone();
    let meters = home
        .rooms
        .iter()
        .flat_map(|room| {
            room.devices.iter().filter_map(|device| {
                let is_load =
                    device.metadata.energy_role.unwrap_or(EnergyRole::Load) == EnergyRole::Load;
                let (capability, value) = capability_number(device, CapabilityKind::Power)?;
                is_load.then(|| EnergyMeterCandidate {
                    device_id: device.id,
                    name: device.name.clone(),
                    room_name: room.name.clone(),
                    power_w: if device.available {
                        power_in_watts(capability, value).max(0.0)
                    } else {
                        0.0
                    },
                    available: device.available,
                })
            })
        })
        .collect::<Vec<_>>();
    let config = state.config.load();
    let links = config
        .energy
        .meter_links
        .iter()
        .map(|link| EnergyMeterLink {
            parent_device_id: link.parent_device_id,
            child_device_id: link.child_device_id,
        })
        .collect::<Vec<_>>();
    let setups = config
        .energy
        .meter_setups
        .iter()
        .map(|setup| EnergyMeterSetup {
            device_id: setup.device_id,
            placement: setup.placement,
            label: setup.label.clone(),
        })
        .collect::<Vec<_>>();
    let poe = state.poe_loads.read().await.clone();
    let overview = build_energy_overview_with_poe(&home, &poe, &HashMap::new(), &config.energy);
    let (quality, coverage) = meter_quality::analyse(
        state.pool.as_ref(),
        &meters,
        &links,
        &setups,
        &overview,
        config.energy.sample_interval_seconds,
    )
    .await;
    EnergyMeterTopology {
        config_writable: state.config_path.is_some(),
        meters,
        links,
        setups,
        quality,
        coverage,
    }
}

async fn validate_devices(state: &AppState, links: &[EnergyMeterLink]) -> Result<(), ApiError> {
    let home = state.home.read().await;
    let meter_ids = home
        .rooms
        .iter()
        .flat_map(|room| &room.devices)
        .filter(|device| {
            device.metadata.energy_role.unwrap_or(EnergyRole::Load) == EnergyRole::Load
                && capability_number(device, CapabilityKind::Power).is_some()
        })
        .map(|device| device.id)
        .collect::<HashSet<_>>();
    if links.iter().all(|link| {
        meter_ids.contains(&link.parent_device_id) && meter_ids.contains(&link.child_device_id)
    }) {
        Ok(())
    } else {
        Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Meter hierarchy can only connect current load devices with power meters.".into(),
        ))
    }
}

async fn save(config: Config, path: std::path::PathBuf) -> Result<Config, ApiError> {
    tokio::task::spawn_blocking(move || {
        config.save_path(&path)?;
        Ok::<Config, anyhow::Error>(config)
    })
    .await
    .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
    .map_err(|error| (StatusCode::UNPROCESSABLE_ENTITY, error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topology_history_includes_additions_changes_and_removals() {
        let first = uuid::Uuid::new_v4();
        let second = uuid::Uuid::new_v4();
        let child = uuid::Uuid::new_v4();
        let previous = [EnergyMeterLinkConfig {
            parent_device_id: first,
            child_device_id: child,
        }];
        let next = [EnergyMeterLinkConfig {
            parent_device_id: second,
            child_device_id: child,
        }];
        assert_eq!(
            changed_relationships(&previous, &next),
            vec![(child, Some(second))]
        );
        assert_eq!(changed_relationships(&previous, &[]), vec![(child, None)]);
    }
}
