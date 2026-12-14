# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Keeps py-evm working on a Python without asyncio.iscoroutinefunction.

The cached_property package py-evm 0.12.1b1 depends on (2.0.1, the last
release) asks asyncio.iscoroutinefunction on every read of a cached
property. Python 3.14 deprecates that function for removal, and a runner
image whose python3 lacks it fails every EVM call. Where it is missing,
it is set to inspect.iscoroutinefunction, which answers the same question.
Imported before titanoboa, so before py-evm."""

import asyncio
import inspect

if not hasattr(asyncio, "iscoroutinefunction"):
    asyncio.iscoroutinefunction = inspect.iscoroutinefunction
