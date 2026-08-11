"""Serialization helpers that keep pyatv objects outside Haven's Rust domain."""

from __future__ import annotations

from typing import Any

from pyatv.const import FeatureName, FeatureState, PairingRequirement
from pyatv.convert import device_state_str, media_type_str, model_str


def enum_text(value: object) -> str:
    raw = getattr(value, "name", None)
    return str(raw if raw is not None else value).lower()


def feature_available(connection: Any, feature: FeatureName) -> bool:
    return connection.features.in_state(FeatureState.Available, feature)


def is_home_media_device(config: Any) -> bool:
    model = (config.device_info.raw_model or "").lower()
    return model.startswith("appletv") or model.startswith("audioaccessory")


def discovered_device(config: Any) -> dict[str, Any]:
    services = []
    for service in config.services:
        services.append(
            {
                "protocol": enum_text(service.protocol),
                "identifier": service.identifier,
                "port": service.port,
                "pairing": enum_text(service.pairing),
                "paired": bool(service.credentials),
            }
        )
    required = [
        item["protocol"]
        for item in services
        if item["pairing"] == enum_text(PairingRequirement.Mandatory) and not item["paired"]
    ]
    info = config.device_info
    return {
        "identifier": config.identifier or next(iter(config.all_identifiers), str(config.address)),
        "identifiers": sorted(config.all_identifiers),
        "name": config.name,
        "address": str(config.address),
        "model": model_str(info.model),
        "model_id": info.raw_model,
        "operating_system": enum_text(info.operating_system),
        "version": info.version,
        "build": info.build_number,
        "mac": str(info.mac) if info.mac else None,
        "deep_sleep": bool(config.deep_sleep),
        "services": services,
        "required_pairing_protocols": required,
        "paired": not required,
    }


async def snapshot(config: Any, connection: Any, playing: Any | None = None) -> dict[str, Any]:
    if playing is None:
        try:
            playing = await connection.metadata.playing()
        except Exception:
            playing = None

    app = connection.metadata.app if feature_available(connection, FeatureName.App) else None
    apps: list[dict[str, str]] = []
    if feature_available(connection, FeatureName.AppList):
        try:
            apps = [
                {"name": item.name, "identifier": item.identifier}
                for item in await connection.apps.app_list()
                if item.name and item.identifier
            ]
            apps.sort(key=lambda item: item["name"].casefold())
        except Exception:
            apps = []

    power = None
    if feature_available(connection, FeatureName.PowerState):
        power = enum_text(connection.power.power_state)

    volume = None
    if feature_available(connection, FeatureName.Volume):
        volume = connection.audio.volume

    data = discovered_device(config)
    data.update(
        {
            "available": True,
            "power": power,
            "playback": device_state_str(playing.device_state).lower() if playing else "idle",
            "media_type": media_type_str(playing.media_type).lower() if playing else None,
            "title": playing.title if playing else None,
            "artist": playing.artist if playing else None,
            "album": playing.album if playing else None,
            "series_name": playing.series_name if playing else None,
            "position_seconds": playing.position if playing else None,
            "duration_seconds": playing.total_time if playing else None,
            "app_name": app.name if app else None,
            "app_identifier": app.identifier if app else None,
            "volume": volume,
            "apps": apps,
            "features": sorted(
                feature.name.lower()
                for feature, info in connection.features.all_features().items()
                if info.state is not FeatureState.Unsupported
            ),
        }
    )
    return data
