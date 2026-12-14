# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tests/py_compat.py: with asyncio.iscoroutinefunction removed, as a later
Python removes it, a contract still deploys and answers on the EVM of
titanoboa; without the module the same run fails."""

import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RUN = """
import asyncio, sys
del asyncio.iscoroutinefunction
sys.path.insert(0, {here!r})
{shim}
if {check}:
    async def co(): pass
    def plain(): pass
    assert asyncio.iscoroutinefunction(co) and not asyncio.iscoroutinefunction(plain)
import boa
c = boa.loads("@external\\n@view\\ndef f() -> uint256:\\n    return 7\\n")
assert c.f() == 7
print("answered")
"""


def _run(shim):
    code = RUN.format(here=HERE, shim="import py_compat" if shim else "", check=shim)
    return subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, timeout=300)


def test_the_evm_answers_without_the_asyncio_function():
    p = _run(True)
    assert p.returncode == 0 and "answered" in p.stdout, p.stderr[-2000:]


def test_without_the_module_the_evm_fails():
    p = _run(False)
    assert p.returncode != 0 and "iscoroutinefunction" in p.stderr
