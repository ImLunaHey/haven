"""Capability-neutral Apple TV command execution."""

from __future__ import annotations

from typing import Any, Awaitable, Callable


async def execute(connection: Any, command: str, value: Any = None) -> None:
    remote: dict[str, Callable[[], Awaitable[None]]] = {
        "play": connection.remote_control.play,
        "pause": connection.remote_control.pause,
        "play_pause": connection.remote_control.play_pause,
        "stop": connection.remote_control.stop,
        "next": connection.remote_control.next,
        "previous": connection.remote_control.previous,
        "home": connection.remote_control.home,
        "home_hold": connection.remote_control.home_hold,
        "menu": connection.remote_control.menu,
        "top_menu": connection.remote_control.top_menu,
        "up": connection.remote_control.up,
        "down": connection.remote_control.down,
        "left": connection.remote_control.left,
        "right": connection.remote_control.right,
        "select": connection.remote_control.select,
        "skip_forward": connection.remote_control.skip_forward,
        "skip_backward": connection.remote_control.skip_backward,
        "volume_up": connection.audio.volume_up,
        "volume_down": connection.audio.volume_down,
        "power_on": connection.power.turn_on,
        "power_off": connection.power.turn_off,
    }
    if command in remote:
        await remote[command]()
        return
    if command == "set_volume":
        await connection.audio.set_volume(float(value))
        return
    if command == "set_position":
        await connection.remote_control.set_position(int(value))
        return
    if command == "launch_app":
        await connection.apps.launch_app(str(value))
        return
    if command == "play_url":
        await connection.stream.play_url(str(value))
        return
    raise ValueError(f"unsupported Apple TV command: {command}")
