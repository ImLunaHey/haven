from types import SimpleNamespace
from unittest import TestCase

from haven_appletv.models import enum_text, is_home_media_device


class ModelTests(TestCase):
    def test_scan_filter_keeps_only_apple_home_media_hardware(self) -> None:
        apple_tv = SimpleNamespace(device_info=SimpleNamespace(raw_model="AppleTV14,1"))
        homepod = SimpleNamespace(device_info=SimpleNamespace(raw_model="AudioAccessory5,1"))
        mac = SimpleNamespace(device_info=SimpleNamespace(raw_model="Mac14,3"))

        self.assertTrue(is_home_media_device(apple_tv))
        self.assertTrue(is_home_media_device(homepod))
        self.assertFalse(is_home_media_device(mac))

    def test_protocol_enums_are_serialized_stably(self) -> None:
        self.assertEqual(enum_text(SimpleNamespace(name="Companion")), "companion")
