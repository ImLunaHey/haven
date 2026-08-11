"""Long-lived local Apple TV discovery, pairing, push, and command bridge."""

from __future__ import annotations

import argparse
import asyncio
import json
import os
import sys
import uuid
from dataclasses import dataclass
from typing import Any

import pyatv
from pyatv.const import FeatureName, FeatureState, Protocol
from pyatv.storage.file_storage import FileStorage

from .commands import execute
from .listeners import DeviceCallbacks
from .models import discovered_device, is_home_media_device, snapshot


@dataclass
class Connection:
    config: Any
    client: Any
    listener: DeviceCallbacks


class AppleTvDaemon:
    def __init__(self, storage_path: str, scan_seconds: int, search_seconds: int) -> None:
        self.storage_path = storage_path
        self.scan_seconds = scan_seconds
        self.search_seconds = search_seconds
        self.storage: FileStorage | None = None
        self.discovered: dict[str, Any] = {}
        self.connections: dict[str, Connection] = {}
        self.pairings: dict[str, tuple[Any, Any]] = {}
        self.write_lock = asyncio.Lock()

    @classmethod
    def from_arguments(cls) -> "AppleTvDaemon":
        parser = argparse.ArgumentParser()
        parser.add_argument("--storage", required=True)
        parser.add_argument("--scan-seconds", required=True, type=int)
        parser.add_argument("--search-seconds", required=True, type=int)
        args = parser.parse_args()
        return cls(args.storage, args.scan_seconds, args.search_seconds)

    async def run(self) -> None:
        os.makedirs(os.path.dirname(os.path.abspath(self.storage_path)), mode=0o700, exist_ok=True)
        self.storage = FileStorage(self.storage_path, asyncio.get_running_loop())
        await self.storage.load()
        await self.emit({"type": "ready"})
        reader = asyncio.create_task(self.read_requests())
        scanner = asyncio.create_task(self.scan_loop())
        done, pending = await asyncio.wait({reader, scanner}, return_when=asyncio.FIRST_COMPLETED)
        for task in pending:
            task.cancel()
        for connection in self.connections.values():
            connection.client.close()
        for task in done:
            task.result()

    async def scan_loop(self) -> None:
        while True:
            try:
                await self.scan()
            except Exception as error:
                await self.emit({"type": "scan_error", "error": str(error)})
            await asyncio.sleep(self.scan_seconds)

    async def scan(self) -> None:
        assert self.storage is not None
        scanned = await pyatv.scan(
            asyncio.get_running_loop(), timeout=self.search_seconds, storage=self.storage
        )
        configs = [config for config in scanned if is_home_media_device(config)]
        current: dict[str, Any] = {}
        for config in configs:
            data = discovered_device(config)
            identifier = data["identifier"]
            current[identifier] = config
            if data["paired"] and identifier not in self.connections:
                await self.connect(config)
        missing = set(self.discovered) - set(current)
        for identifier in missing:
            await self.disconnect(identifier, "not discovered")
        self.discovered = current
        await self.emit(
            {"type": "discovery", "devices": [discovered_device(item) for item in current.values()]}
        )

    async def connect(self, config: Any) -> None:
        assert self.storage is not None
        identifier = discovered_device(config)["identifier"]
        try:
            client = await pyatv.connect(
                config, asyncio.get_running_loop(), storage=self.storage
            )
        except Exception as error:
            await self.emit({"type": "availability", "identifier": identifier, "available": False, "error": str(error)})
            return
        listener = DeviceCallbacks(self, identifier)
        client.listener = listener
        client.power.listener = listener
        client.audio.listener = listener
        if client.features.in_state(FeatureState.Available, FeatureName.PushUpdates):
            client.push_updater.listener = listener
            client.push_updater.start()
        self.connections[identifier] = Connection(config, client, listener)
        await self.emit_snapshot(identifier)

    async def disconnect(self, identifier: str, reason: str) -> None:
        connection = self.connections.pop(identifier, None)
        if connection:
            connection.client.close()
        await self.emit({"type": "availability", "identifier": identifier, "available": False, "error": reason})

    async def connection_lost(self, identifier: str, reason: str) -> None:
        await self.disconnect(identifier, reason)

    async def emit_snapshot(self, identifier: str, playing: Any | None = None) -> None:
        connection = self.connections.get(identifier)
        if not connection:
            return
        try:
            state = await snapshot(connection.config, connection.client, playing)
            await self.emit({"type": "state", "device": state})
        except Exception as error:
            await self.emit_error(identifier, str(error))

    async def emit_error(self, identifier: str, error: str) -> None:
        await self.emit({"type": "device_error", "identifier": identifier, "error": error})

    async def read_requests(self) -> None:
        while line := await asyncio.to_thread(sys.stdin.readline):
            try:
                request = json.loads(line)
                result = await self.handle(request)
                await self.respond(request.get("request_id"), result=result)
            except Exception as error:
                request_id = request.get("request_id") if isinstance(request, dict) else None
                await self.respond(request_id, error=str(error))

    async def handle(self, request: dict[str, Any]) -> Any:
        action = request.get("action")
        if action == "scan":
            await self.scan()
            return [discovered_device(item) for item in self.discovered.values()]
        if action == "pair_start":
            return await self.pair_start(str(request["identifier"]), str(request["protocol"]))
        if action == "pair_finish":
            return await self.pair_finish(str(request["session_id"]), str(request["pin"]))
        if action == "command":
            identifier = str(request["identifier"])
            connection = self.connections.get(identifier)
            if not connection:
                raise ValueError("Apple TV is not connected")
            await execute(connection.client, str(request["command"]), request.get("value"))
            await self.emit_snapshot(identifier)
            return {"accepted": True}
        if action == "forget":
            return await self.forget(str(request["identifier"]))
        raise ValueError(f"unsupported request action: {action}")

    async def pair_start(self, identifier: str, protocol_name: str) -> dict[str, Any]:
        assert self.storage is not None
        config = self.discovered.get(identifier)
        if not config:
            raise ValueError("Apple TV is no longer discoverable")
        protocols = {
            "airplay": Protocol.AirPlay,
            "companion": Protocol.Companion,
            "raop": Protocol.RAOP,
        }
        try:
            protocol = protocols[protocol_name.lower()]
        except KeyError as error:
            raise ValueError("unsupported Apple TV pairing protocol") from error
        handler = await pyatv.pair(
            config,
            protocol,
            asyncio.get_running_loop(),
            storage=self.storage,
            name="Haven",
        )
        await handler.begin()
        session_id = str(uuid.uuid4())
        self.pairings[session_id] = (config, handler)
        return {
            "session_id": session_id,
            "protocol": protocol_name.lower(),
            "device_provides_pin": handler.device_provides_pin,
        }

    async def pair_finish(self, session_id: str, pin: str) -> dict[str, Any]:
        assert self.storage is not None
        pair = self.pairings.pop(session_id, None)
        if not pair:
            raise ValueError("pairing session expired")
        config, handler = pair
        if not pin.isdigit() or len(pin) > 8:
            await handler.close()
            raise ValueError("pairing PIN must contain only digits")
        handler.pin(int(pin))
        try:
            await handler.finish()
            if not handler.has_paired:
                raise ValueError("Apple TV rejected the pairing PIN")
            await self.storage.update_settings(config)
            await self.storage.save()
        finally:
            await handler.close()
        await self.scan()
        data = discovered_device(config)
        return {"paired": True, "remaining_protocols": data["required_pairing_protocols"]}

    async def forget(self, identifier: str) -> dict[str, bool]:
        assert self.storage is not None
        await self.disconnect(identifier, "pairing removed")
        config = self.discovered.get(identifier)
        if config:
            settings = await self.storage.get_settings(config)
            await self.storage.remove_settings(settings)
            await self.storage.save()
        await self.scan()
        return {"forgotten": True}

    async def respond(self, request_id: str | None, result: Any = None, error: str | None = None) -> None:
        await self.emit({"type": "response", "request_id": request_id, "ok": error is None, "result": result, "error": error})

    async def emit(self, value: dict[str, Any]) -> None:
        async with self.write_lock:
            print(json.dumps(value, separators=(",", ":")), flush=True)
