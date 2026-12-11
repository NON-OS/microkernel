# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The reentrancy check passes src/ and refuses an external that reaches an
extcall unguarded, directly, through its own internal or through a module."""

import glob
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
from check_reentrancy import findings  # noqa: E402

HEAD = "# pragma version 0.4.3\ninterface T:\n    def f(): nonpayable\n"


def write(tmp_path, name, body):
    p = tmp_path / name
    p.write_text(HEAD + body)
    return str(p)


def test_sources_clean():
    assert findings(sorted(glob.glob(os.path.join(HERE, "..", "src", "*.vy")))) == []


def test_direct_unguarded(tmp_path):
    p = write(tmp_path, "a.vy", "@external\ndef g(t: address):\n    extcall T(t).f()\n")
    assert len(findings([p])) == 1


def test_through_internal(tmp_path):
    p = write(tmp_path, "a.vy", "@internal\ndef h(t: address):\n    extcall T(t).f()\n"
              "@external\ndef g(t: address):\n    self.h(t)\n")
    assert len(findings([p])) == 1


def test_through_module(tmp_path):
    m = write(tmp_path, "m.vy", "@internal\ndef h(t: address):\n    extcall T(t).f()\n")
    a = write(tmp_path, "a.vy", "import m\n@external\ndef g(t: address):\n    m.h(t)\n")
    assert len(findings([m, a])) == 1


def test_guarded_passes(tmp_path):
    p = write(tmp_path, "a.vy", "@external\n@nonreentrant\ndef g(t: address):\n"
              "    extcall T(t).f()\n")
    assert findings([p]) == []
