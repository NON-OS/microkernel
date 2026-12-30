# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The bluetooth-none row reads the words the Bluetooth page of Settings
puts on serial for a machine with no controller, as the page has them:
the controller row of capsule_settings bluetooth/panel/said.rs, said by
bluetooth/service/poll.rs as `[SETTINGS] Bluetooth: <row>`."""

import re
import sys
import unittest
from pathlib import Path

import tomllib

ROOT = Path(__file__).resolve().parents[2]
PANEL = ROOT / "userland/capsule_settings/src/bluetooth/panel"
SAID = "[SETTINGS] Bluetooth: "
sys.path.insert(0, str(ROOT / "tools"))


def const(path, name):
    return re.search(rf'pub const {name}: &str = "([^"]*)";', path.read_text()).group(1)


def no_controller():
    """What the row says with no controller: none found, or no service."""
    unreached = re.search(r'Reach::NoService \| Reach::Unasked => "([^"]*)"', (PANEL / "notice.rs").read_text())
    return [const(PANEL / "act.rs", "NO_CONTROLLER_FOUND"), unreached.group(1)]


def ready():
    return re.search(r'h\.controller => \("([^"]*)"', (PANEL / "said.rs").read_text()).group(1)


def judged():
    rows = tomllib.loads((ROOT / "tools/nonos_test_image/rows.toml").read_text())["row"]
    return next(r for r in rows if r["id"] == "bluetooth-none")["pass"]


class BluetoothNone(unittest.TestCase):
    def test_each_row_the_page_says_with_no_controller_passes(self):
        regex = next(c for c in judged() if c.startswith("regex:"))[len("regex:"):]
        for words in no_controller():
            self.assertRegex(SAID + words, regex, words)

    def test_a_ready_controller_is_what_the_row_refuses(self):
        regex = next(c for c in judged() if c.startswith("regex:"))[len("regex:"):]
        self.assertNotRegex(SAID + ready(), regex)
        self.assertIn("none:" + SAID + ready(), judged())


if __name__ == "__main__":
    unittest.main()
