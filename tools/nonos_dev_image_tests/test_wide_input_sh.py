# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
"""The child nonos/user_wide_input starts is a program the development store
lays where the spawn looks for it: posix_spawnp looks a bare name up under
/capsules alone (nonos_musl overlay/src/nonos/spawn.c), and sh is laid at
/bin/sh, so a bare "sh" was never found and the test failed with "sh did
not start"."""

import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
TEST = ROOT / "userland/nonos_musl/test/nonos/user_wide_input.c"
SPAWN = ROOT / "userland/nonos_musl/overlay/src/nonos/spawn.c"


def laid():
    """Every path the store lays, with and without its .elf."""
    paths = {e["path"] for g in json.loads((ROOT / "tools/nix/store.json").read_text()).values() for e in g}
    return paths | {p[:-len(".elf")] for p in paths if p.endswith(".elf")}


class WideInputSh(unittest.TestCase):
    def test_the_child_is_started_where_the_store_lays_it(self):
        text = TEST.read_text()
        spawns = re.findall(r'posix_spawn(p?)\(&pid, "([^"]+)"', text)
        self.assertEqual(len(spawns), 1, spawns)
        search, name = spawns[0]
        path = f"/capsules/{name}" if search and "/" not in name else name
        self.assertIn(path, laid())

    def test_a_bare_name_is_looked_up_under_capsules_alone(self):
        self.assertIn('snprintf(named, sizeof named, "/capsules/%s", path)', SPAWN.read_text())
        self.assertNotIn("/capsules/sh", laid())


if __name__ == "__main__":
    unittest.main()
