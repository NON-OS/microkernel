# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The policy root is enrolled again when the capsule set changes, and only
then (mk/26-enrolled-set.mk, read by make)."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MAKEFILE = f"""TARGET_DIR := target
ZK_CAPSULE_ROOT := root
NONOS_ENROLLED_CAPSULES ?= a b
a_BIN := a.bin
b_BIN := b.bin
c_BIN := c.bin
$(ZK_CAPSULE_ROOT): $(foreach s,$(NONOS_ENROLLED_CAPSULES),$($(s)_BIN))
\t@echo proved >> proofs
\t@touch $@
include {ROOT}/mk/26-enrolled-set.mk
"""
WITH_C = "NONOS_ENROLLED_CAPSULES=a b c"
REUSE = "NONOS_TRUST_REUSE=1"


class EnrolledSet(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.d = Path(d.name)
        (self.d / "Makefile").write_text(MAKEFILE)
        (self.d / "proofs").write_text("")
        for n in "abc":
            (self.d / f"{n}.bin").write_text(n)

    def proves(self, *args):
        """Whether make of the root with `args` enrolled."""
        # An older make compares whole seconds: put what is there in an earlier one.
        for f in self.d.rglob("*"):
            then = f.stat().st_mtime_ns - 2 * 10**9
            os.utime(f, ns=(then, then))
        before = (self.d / "proofs").read_text()
        subprocess.run(["make", "-s", "-C", str(self.d), "root", *args], check=True)
        return (self.d / "proofs").read_text() != before

    def test_a_binary_built_before_that_joins_the_set_is_enrolled(self):
        self.assertTrue(self.proves())
        self.assertTrue(self.proves(WITH_C))
        self.assertTrue(self.proves())
        self.assertTrue(self.proves(WITH_C))

    def test_the_same_set_is_enrolled_once(self):
        self.assertTrue(self.proves())
        self.assertFalse(self.proves())

    def test_a_reuse_build_enrolls_for_no_list(self):
        self.assertTrue(self.proves(REUSE))
        self.assertFalse(self.proves(REUSE, WITH_C))


if __name__ == "__main__":
    unittest.main()
