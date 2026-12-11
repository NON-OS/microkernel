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

"""A clean development build ran nix derivations side by side on every core
and passed 8 GiB on a 4-core, 8 GiB machine. nonos-dev-image now gives nix
max-jobs and cores from the machine CPUs and memory, at 1.5 GiB a rustc
within three quarters of memory, and adds them to any NIX_CONFIG already
set (the store of the build budget among them)."""

import importlib.machinery
import importlib.util
import os
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(os.path.dirname(HERE), "nonos-dev-image")


def load():
    loader = importlib.machinery.SourceFileLoader("nonos_dev_image_limits", TOOL)
    spec = importlib.util.spec_from_loader("nonos_dev_image_limits", loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


class Limits(unittest.TestCase):
    def setUp(self):
        self.m = load()

    def test_the_budget_machine_fits_its_six_gib(self):
        jobs, cores = self.m.build_limits(4, 8)
        self.assertEqual((jobs, cores), (2, 2))
        self.assertLessEqual(jobs * cores * self.m.RUSTC_GIB, 6)

    def test_every_machine_stays_in_its_share_and_uses_a_core(self):
        for cpus in (1, 2, 4, 8, 16, 32):
            for gib in (2, 4, 8, 16, 64):
                jobs, cores = self.m.build_limits(cpus, gib)
                self.assertGreaterEqual(min(jobs, cores), 1)
                self.assertLessEqual(jobs * cores, cpus)
                if gib * self.m.BUILD_SHARE >= self.m.RUSTC_GIB:
                    self.assertLessEqual(jobs * cores * self.m.RUSTC_GIB, gib * self.m.BUILD_SHARE)

    def test_the_limits_follow_any_nix_config_already_set(self):
        env = {"NIX_CONFIG": "store = /tmp/budget-store", "NONOS_BUILD_JOBS": "3"}
        with mock.patch.dict(os.environ, env):
            cfg = self.m.nix_config()
        self.assertTrue(cfg.startswith("store = /tmp/budget-store\n"))
        self.assertIn("max-jobs = 3", cfg)


if __name__ == "__main__":
    unittest.main()
