# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Every Linux program the test image carries can be proved: the Linux
personality reads three files beside a program before it runs it (its
publisher certificate, manifest and proof trailer, capsule_linux
attest.rs), and a program missing one is refused before it starts. The
programs are those userland/linux_userland/Userland.mk declares as guests
of every image, the store the image lays is tools/nix/store.json, and the
groups it lays are those of nonos.toml."""

import json
import re
import sys
import tomllib
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE.parent))

PROOFS = (".nonos_id_cert.bin", ".manifest.bin", ".zk_trailer.bin")
GUEST = re.compile(r"\$\(eval \$\(call LINUX_USERLAND_GUEST,([a-z0-9_]+),\d+,\d+,[^,]+,(/[^)\s]+)\)\)")
TRUST = "nonos-data/trust/capsules"


def guests(text):
    """(name, path in the Linux tree) of every guest program a makefile declares."""
    return GUEST.findall(text)


def store(groups):
    """The store paths the image lays from `groups` of store.json, each to its file."""
    data = json.loads((ROOT / "tools/nix/store.json").read_text())
    return {e["path"]: e["file"] for g in groups for e in data.get(g, [])}


def unproved(programs, laid, root=ROOT):
    """What keeps each program from being proved: a program or a proof file
    not laid, or laid from a file the tree does not have."""
    why = []
    for name, path in programs:
        at = "/linux" + path
        if at not in laid:
            why.append(f"{at}: not in the store")
        for suffix in PROOFS:
            want = f"{TRUST}/userland_{name}{suffix}"
            got = laid.get(at + suffix)
            if got is None:
                why.append(f"{at}{suffix}: not in the store")
            elif got != want:
                why.append(f"{at}{suffix}: laid from {got}, not {want}")
            elif not (root / got).is_file():
                why.append(f"{at}{suffix}: {got} is not in the tree")
    return why


def image_groups():
    """The store groups nonos.toml lays that hold Linux programs."""
    s = tomllib.loads((ROOT / "nonos.toml").read_text()).get("store", {})
    return [g for g in ("linux",) if s.get(g, True)]


class LinuxProofs(unittest.TestCase):
    def setUp(self):
        self.programs = guests((ROOT / "userland/linux_userland/Userland.mk").read_text())

    def test_the_makefile_declares_the_programs_rows_run(self):
        names = dict(self.programs)
        self.assertIn("perl", names)
        self.assertEqual(names["perl"], "/usr/bin/perl")
        self.assertGreater(len(self.programs), 10)

    def test_the_test_image_lays_the_linux_programs(self):
        self.assertIn("linux", image_groups())

    def test_every_program_has_its_three_proofs_in_the_store_and_the_tree(self):
        self.assertEqual(unproved(self.programs, store(image_groups())), [])

    def test_every_linux_program_of_the_store_has_its_three_proofs(self):
        laid = store(image_groups())
        programs = [p for p, f in laid.items() if p.startswith("/linux/") and "/release/userland_" in f]
        self.assertTrue(programs)
        missing = [p + s for p in programs for s in PROOFS if p + s not in laid]
        self.assertEqual(missing, [])

    def test_a_proof_missing_from_the_store_is_named(self):
        laid = store(image_groups())
        del laid["/linux/usr/bin/perl.zk_trailer.bin"]
        self.assertEqual(unproved([("perl", "/usr/bin/perl")], laid),
                         ["/linux/usr/bin/perl.zk_trailer.bin: not in the store"])

    def test_a_proof_file_the_tree_lacks_is_named(self):
        laid = store(image_groups())
        why = unproved([("perl", "/usr/bin/perl")], laid, root=Path("/nonexistent"))
        self.assertEqual(len(why), 3)
        self.assertTrue(all("is not in the tree" in w for w in why))


if __name__ == "__main__":
    unittest.main()
