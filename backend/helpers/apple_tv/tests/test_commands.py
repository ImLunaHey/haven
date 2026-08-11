from types import SimpleNamespace
from unittest import IsolatedAsyncioTestCase
from unittest.mock import AsyncMock

from haven_appletv.commands import execute


class CommandTests(IsolatedAsyncioTestCase):
    def setUp(self) -> None:
        self.connection = SimpleNamespace(
            remote_control=SimpleNamespace(
                play=AsyncMock(), pause=AsyncMock(), play_pause=AsyncMock(), stop=AsyncMock(),
                next=AsyncMock(), previous=AsyncMock(), home=AsyncMock(), home_hold=AsyncMock(),
                menu=AsyncMock(), top_menu=AsyncMock(), up=AsyncMock(), down=AsyncMock(),
                left=AsyncMock(), right=AsyncMock(), select=AsyncMock(),
                skip_forward=AsyncMock(), skip_backward=AsyncMock(), set_position=AsyncMock(),
            ),
            audio=SimpleNamespace(
                volume_up=AsyncMock(), volume_down=AsyncMock(), set_volume=AsyncMock(),
            ),
            power=SimpleNamespace(turn_on=AsyncMock(), turn_off=AsyncMock()),
            apps=SimpleNamespace(launch_app=AsyncMock()),
            stream=SimpleNamespace(play_url=AsyncMock()),
        )

    async def test_remote_and_typed_controls_call_the_protocol_surface(self) -> None:
        await execute(self.connection, "home")
        await execute(self.connection, "set_volume", 42)
        await execute(self.connection, "launch_app", "org.jellyfin")

        self.connection.remote_control.home.assert_awaited_once()
        self.connection.audio.set_volume.assert_awaited_once_with(42.0)
        self.connection.apps.launch_app.assert_awaited_once_with("org.jellyfin")

    async def test_unknown_commands_are_rejected(self) -> None:
        with self.assertRaisesRegex(ValueError, "unsupported Apple TV command"):
            await execute(self.connection, "factory_reset")
