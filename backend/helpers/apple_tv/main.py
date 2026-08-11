#!/usr/bin/env python3
"""Haven's line-delimited JSON bridge to the local pyatv controller."""

import asyncio

from haven_appletv.daemon import AppleTvDaemon


if __name__ == "__main__":
    asyncio.run(AppleTvDaemon.from_arguments().run())
