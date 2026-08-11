"""pyatv listeners that translate local push callbacks into daemon events."""

from __future__ import annotations

import asyncio
from typing import Any

from pyatv.interface import AudioListener, DeviceListener, PowerListener, PushListener


class DeviceCallbacks(DeviceListener, PushListener, PowerListener, AudioListener):
    def __init__(self, daemon: Any, identifier: str) -> None:
        self.daemon = daemon
        self.identifier = identifier

    def _snapshot(self, playing: Any | None = None) -> None:
        asyncio.create_task(self.daemon.emit_snapshot(self.identifier, playing))

    def connection_lost(self, exception: Exception) -> None:
        asyncio.create_task(self.daemon.connection_lost(self.identifier, str(exception)))

    def connection_closed(self) -> None:
        asyncio.create_task(self.daemon.connection_lost(self.identifier, "connection closed"))

    def playstatus_update(self, updater: Any, playstatus: Any) -> None:
        self._snapshot(playstatus)

    def playstatus_error(self, updater: Any, exception: Exception) -> None:
        asyncio.create_task(self.daemon.emit_error(self.identifier, str(exception)))

    def powerstate_update(self, old_state: Any, new_state: Any) -> None:
        self._snapshot()

    def volume_update(self, old_level: float, new_level: float) -> None:
        self._snapshot()

    def volume_device_update(self, output_device: Any, old_level: float, new_level: float) -> None:
        self._snapshot()

    def outputdevices_update(self, old_devices: list[Any], new_devices: list[Any]) -> None:
        self._snapshot()
