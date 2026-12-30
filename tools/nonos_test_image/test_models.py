# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The drive of models is signed with the keys of the copy alone, whether the
copy lies in the checkout or behind a link to a build folder."""

import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from nonos_test_image import models  # noqa: E402

SEEDS = ("nonos_trust_anchor_ed25519.seed", "nonos_trust_anchor_mldsa65.seed")


class Keys(unittest.TestCase):
    def setUp(self):
        self.base = Path(tempfile.mkdtemp()).resolve()
        self.addCleanup(shutil.rmtree, self.base)
        self.root = self.base / "checkout"
        (self.root / "target/dev").mkdir(parents=True)

    def copy(self, at):
        (at / ".keys").mkdir(parents=True)
        for seed in SEEDS:
            (at / ".keys" / seed).write_text("a test seed")
        return at

    def test_a_copy_in_the_checkout_signs(self):
        self.copy(self.root / "target/dev/tree")
        self.assertIn("--sign-ed25519", models.commands(self.root, ())[1])

    def test_a_copy_behind_a_link_signs(self):
        (self.root / "target/dev/tree").symlink_to(self.copy(self.base / "cache/tree"))
        self.assertIn("--sign-mldsa65", models.commands(self.root, ())[1])

    def test_a_key_that_links_out_of_the_copy_is_refused(self):
        other = self.copy(self.base / "other")
        for seed in SEEDS:
            tree = self.copy(self.base / "trees" / seed)
            (tree / ".keys" / seed).unlink()
            (tree / ".keys" / seed).symlink_to(other / ".keys" / seed)
            link = self.root / "target/dev/tree"
            link.unlink(missing_ok=True)
            link.symlink_to(tree)
            with self.assertRaisesRegex(SystemExit, "a key outside the copy"):
                models.commands(self.root, ())


if __name__ == "__main__":
    unittest.main()
