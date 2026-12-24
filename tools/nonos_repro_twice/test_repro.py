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
"""Which capsules a keyless machine builds twice, the two environments, and
the verdict: a pass only when every file came out twice and the same."""

import tempfile
import unittest
from pathlib import Path

import tomllib

from nonos_repro_twice import (
    QUICK, UNSIGNED_RELEASE, capsules, env_for, kernel_env, outputs, unsigned_args, verdict)

ROOT = Path(__file__).resolve().parents[2]

REG = [
    {"slug": "a", "build_std": "core,alloc", "prebuilt": "", "target": "x86_64-nonos-user"},
    {"slug": "b", "build_std": "core", "prebuilt": "", "target": "x86_64-nonos-user"},
    {"slug": "std", "build_std": "std,panic_abort", "prebuilt": "", "target": "x86_64-nonos-user"},
    {"slug": "pre", "build_std": "core,alloc", "prebuilt": "target/x", "target": "x86_64-nonos-user"},
    {"slug": "musl", "build_std": "core,alloc", "prebuilt": "", "target": "x86_64-unknown-linux-musl"},
]


class Capsules(unittest.TestCase):
    def test_only_source_built_no_std_user_capsules(self):
        self.assertEqual([e["slug"] for e in capsules(REG)], ["a", "b"])

    def test_only_keeps_named(self):
        self.assertEqual([e["slug"] for e in capsules(REG, ("b",))], ["b"])

    def test_only_refuses_a_slug_not_built_here(self):
        with self.assertRaises(ValueError):
            capsules(REG, ("std",))
        with self.assertRaises(ValueError):
            capsules(REG, ("typo",))


class Quick(unittest.TestCase):
    def test_every_quick_capsule_is_built_here(self):
        # --quick names its capsules; one renamed or moved out of what this
        # builds would make the check refuse to start, not pass on fewer.
        import json

        root = Path(__file__).resolve().parents[2]
        entries = json.loads((root / "tools" / "nix" / "capsules.json").read_text())
        self.assertEqual(sorted(e["slug"] for e in capsules(entries, QUICK)), sorted(QUICK))

    def test_quick_names_one_of_each_kind(self):
        self.assertEqual(len(QUICK), len(set(QUICK)))
        self.assertTrue(any(s.startswith("driver-") for s in QUICK))


class Envs(unittest.TestCase):
    def test_first_drops_the_epoch_second_takes_the_commit_time(self):
        base = {"SOURCE_DATE_EPOCH": "9", "PATH": "/bin"}
        one, two = env_for(0, 1234, base), env_for(1, 1234, base)
        self.assertNotIn("SOURCE_DATE_EPOCH", one)
        self.assertEqual(two["SOURCE_DATE_EPOCH"], "1234")
        self.assertNotEqual(one["TZ"], two["TZ"])
        self.assertEqual(one["PATH"], "/bin")
        self.assertEqual(base["SOURCE_DATE_EPOCH"], "9")

    def test_both_kernels_take_the_commit_time_and_the_key(self):
        # Without it the first kernel embeds 0 as its build time and the two
        # differ in the manifest alone, a difference make and nix never make.
        one, two = env_for(0, 1234, {}), env_for(1, 1234, {})
        k1, k2 = kernel_env(one, 1234, "/k"), kernel_env(two, 1234, "/k")
        self.assertEqual(k1["SOURCE_DATE_EPOCH"], "1234")
        self.assertEqual(k2["SOURCE_DATE_EPOCH"], "1234")
        self.assertEqual(k1["NONOS_SIGNING_KEY"], "/k")
        self.assertNotEqual(k1["TZ"], k2["TZ"])
        self.assertNotIn("SOURCE_DATE_EPOCH", one)


class Unsigned(unittest.TestCase):
    def setUp(self):
        with open(ROOT / "Cargo.toml", "rb") as f:
            self.release = tomllib.load(f)["profile"]["release"]
        self.set = dict(c.split("=", 1) for c in UNSIGNED_RELEASE)

    def test_every_release_setting_is_carried(self):
        # A release setting the dev overrides miss would build a kernel
        # that is not the release kernel, and the check would compare
        # something nobody ships.
        for k, v in self.release.items():
            want = f'"{v}"' if isinstance(v, str) else str(v).lower()
            self.assertEqual(self.set.get(f"profile.dev.{k}"), want, k)

    def test_dev_settings_release_leaves_at_default_are_reset(self):
        self.assertEqual(self.set["profile.dev.debug-assertions"], "false")
        self.assertEqual(self.set["profile.dev.incremental"], "false")
        self.assertEqual(self.set['profile.dev.package."*".opt-level'],
                         str(self.release["opt-level"]))

    def test_each_override_is_one_config_argument(self):
        args = unsigned_args()
        self.assertEqual(args[0::2], ["--config"] * len(UNSIGNED_RELEASE))
        self.assertEqual(tuple(args[1::2]), UNSIGNED_RELEASE)


class Verdict(unittest.TestCase):
    def test_pass_names_the_count(self):
        status, lines = verdict({"x": "1", "y": "2"}, {"x": "1", "y": "2"})
        self.assertEqual((status, lines[-1]), (0, "REPRO: 2 files identical"))

    def test_a_difference_fails_and_is_named(self):
        status, lines = verdict({"x": "1" * 64}, {"x": "2" * 64})
        self.assertEqual(status, 1)
        self.assertTrue(lines[0].startswith("differs: x "))

    def test_a_file_built_once_fails(self):
        status, lines = verdict({"x": "1", "y": "2"}, {"x": "1"})
        self.assertEqual(status, 1)
        self.assertIn("built once: y", lines)

    def test_a_capsule_not_built_fails_named_but_counts_the_rest(self):
        status, lines = verdict({"x": "1"}, {"x": "1"}, ("m",))
        self.assertEqual(status, 1)
        self.assertIn("not built from a bare tree: m", lines)
        self.assertEqual(lines[-1], "REPRO: 1 files identical, 1 capsules not built")

    def test_nothing_built_is_no_pass(self):
        self.assertEqual(verdict({}, {})[0], 1)


class Outputs(unittest.TestCase):
    def test_every_file_by_relative_name(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "k").mkdir()
            (Path(d) / "k" / "f").write_bytes(b"abc")
            got = outputs(d)
        self.assertEqual(list(got), ["k/f"])
        self.assertEqual(got["k/f"], "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")


if __name__ == "__main__":
    unittest.main()
