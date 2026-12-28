# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""An image of your own: the config read, the check before the build that
names a missing feature or the kernel's refusal, and the proof after it
that the packed kernel is the one asked for, on made-up build trees."""

import json
import os
import random
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(ROOT / "tools"))

import nonos_own_image as own  # noqa: E402
from nonos_own_image import guards  # noqa: E402

BASE = "microkernel-core,nonos-production,capsule-serial-debug"


class Config(unittest.TestCase):
    def test_a_config_reads_into_its_variables(self):
        cfg = own.read_config("# a comment\n\nNONOS_PROFILE := custom\nNONOS_CUSTOM_FEATURES := a,b ,c\nX ?= 1\nY = \n")
        self.assertEqual(cfg, {"NONOS_PROFILE": "custom", "NONOS_CUSTOM_FEATURES": "a,b ,c", "X": "1", "Y": ""})
        self.assertEqual(own.asked(cfg), ["a", "b", "c"])

    def test_a_profile_alone_builds_its_name(self):
        self.assertEqual(own.asked({"NONOS_PROFILE": "microkernel-full-gui"}), ["microkernel-full-gui"])
        for cfg in ({"NONOS_PROFILE": "custom"}, {}, {"NONOS_PROFILE": "custom", "NONOS_CUSTOM_FEATURES": " , "}):
            with self.assertRaises(own.ConfigError):
                own.asked(cfg)

    def test_names_no_build_could_take_are_refused(self):
        for cfg, said in (({"NONOS_CUSTOM_FEATURES": "a,b c"}, "'b c' is not a feature name"),
                          ({"NONOS_PROFILE": "a,b"}, "'a,b' is not a profile name"),
                          ({"NONOS_PROFILE": "-x"}, "not a profile name")):
            with self.assertRaisesRegex(own.ConfigError, said):
                own.asked(cfg)

    def test_a_line_that_is_not_an_assignment_is_refused_with_its_number(self):
        with self.assertRaisesRegex(own.ConfigError, "line 2"):
            own.read_config("A := 1\nnot one\n")

    def test_fuzzed_configs_read_or_are_refused(self):
        rnd = random.Random(6)
        alphabet = list("AB_:=?# ,\n") + ["NONOS_CUSTOM_FEATURES", "NONOS_PROFILE", "custom", "a"]
        for _ in range(3000):
            text = "".join(rnd.choice(alphabet) for _ in range(rnd.randrange(0, 30)))
            try:
                cfg = own.read_config(text)
            except own.ConfigError:
                continue
            try:
                feats = own.asked(cfg)
            except own.ConfigError:
                continue
            self.assertTrue(feats and all(own.NAME.match(f) for f in feats))


class Check(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.found = guards.sites(ROOT)

    def check(self, features, smp=True):
        return own.check(ROOT, {"NONOS_CUSTOM_FEATURES": features}, smp, found=self.found)

    def test_a_buildable_set_passes(self):
        self.assertEqual(self.check(BASE), [])

    def test_an_unknown_feature_is_named_before_any_guard(self):
        self.assertEqual(self.check(BASE + ",no-such,nonos-capsule-nsh-front"),
                         ["missing feature no-such: Cargo.toml defines no such kernel feature; run make menu again"])

    def test_each_guard_set_off_is_said_with_where_it_is(self):
        lines = self.check(BASE + ",nonos-capsule-nsh-front")
        self.assertTrue(lines and all(l.startswith("refused: ") for l in lines))
        self.assertTrue(any("nsh.attest" in l and "(src/lib.rs:" in l for l in lines))

    def test_a_feature_no_kernel_for_nonos_builds_with_is_refused(self):
        self.assertEqual(self.check(BASE + ",std"),
                         ["refused: std builds the kernel for the tests of the host, not for NONOS (Cargo.toml)"])
        self.assertEqual(self.check(BASE + ",nonos-capsule-driver-gpio"),
                         ["refused: nonos-capsule-driver-gpio names a capsule no image carries "
                          "(userland/capsule_driver_gpio/Capsule.mk)"])
        self.assertEqual(self.check(BASE + ",nonos-capsule-driver-i2c-pci"), [], "a capsule an image carries")
        self.assertEqual(self.check(BASE + ",nonos-matrix-usb-probe"),
                         ["refused: nonos-matrix-usb-probe is a boot-matrix probe; only the matrix USB kernel "
                          "builds it (mk/40-boot-verify.mk)"])

    def test_the_build_adds_nonos_smp_unless_told_not_to(self):
        self.assertEqual(own.with_smp(["a"], True), ["a", "nonos-smp"])
        self.assertEqual(own.with_smp(["a", "nonos-smp"], True), ["a", "nonos-smp"])
        self.assertEqual(own.with_smp(["a"], False), ["a"])
        proof = "nonos-smp-shootdown-proof"
        self.assertTrue(self.check(BASE + "," + proof, smp=True))


class MadeUpKernel(unittest.TestCase):
    def test_the_check_sees_the_nonos_smp_the_build_adds(self):
        d = Path(tempfile.mkdtemp())
        (d / "Cargo.toml").write_text('[features]\na = []\nnonos-smp = ["b"]\nb = []\n')
        guard = [guards.Site("src/x.rs", 3, (("is", "feature", "b"), ("is", "feature", "a")), "no b beside a")]
        cfg = {"NONOS_CUSTOM_FEATURES": "a"}
        self.assertEqual(own.check(d, cfg, smp=True, found=guard), ["refused: no b beside a (src/x.rs:3)"])
        self.assertEqual(own.check(d, cfg, smp=False, found=guard), [])


class Prove(unittest.TestCase):
    def setUp(self):
        self.d = Path(tempfile.mkdtemp())
        self.cfg = {"NONOS_CUSTOM_FEATURES": "a,b", "NONOS_CUSTOM_SLUGS": "vfs ramfs"}
        for f, data in ((own.KERNEL, b"kernel"), (own.LOADER, b"loader")):
            (self.d / f).parent.mkdir(parents=True, exist_ok=True)
            (self.d / f).write_bytes(data)

    def record(self, features, name="custom from .nonos-config"):
        (self.d / own.RECORD).parent.mkdir(parents=True, exist_ok=True)
        (self.d / own.RECORD).write_text(f"{name}\n{features}\n")

    def test_a_kernel_built_as_asked_is_proved_and_recorded(self):
        self.record("a,b,nonos-smp")
        lines, rec = own.prove(self.d, self.cfg, b"config")
        self.assertEqual(lines, [])
        self.assertEqual((rec["asked"], rec["built"], rec["slugs"]), (["a", "b", "nonos-smp"], ["a", "b", "nonos-smp"],
                                                                     ["vfs", "ramfs"]))
        self.assertEqual(rec["kernel_sha256"], own.sha256(self.d / own.KERNEL))
        self.assertEqual(rec["loader_sha256"], own.sha256(self.d / own.LOADER))
        path = own.write(self.d, rec)
        self.assertEqual(json.loads(path.read_text()), rec)

    def test_a_kernel_built_from_other_features_is_named(self):
        self.record("a,c,nonos-smp", "microkernel-core (default)")
        lines, rec = own.prove(self.d, self.cfg, b"x")
        self.assertIsNone(rec)
        self.assertEqual(lines, ["the kernel was built as microkernel-core (default), not as asked; it has c; it lacks b; run make image again"])

    def test_nonos_smp_must_match_what_the_build_adds(self):
        self.record("a,b")
        self.assertIn("without nonos-smp", own.prove(self.d, self.cfg, b"x")[0][0])
        self.assertEqual(own.prove(self.d, self.cfg, b"x", smp=False)[0], [])

    def test_no_record_or_no_packed_image_is_named(self):
        self.assertIn("no target/kernel.profile", own.prove(self.d, self.cfg, b"x")[0][0])
        self.record("a,b,nonos-smp")
        (self.d / own.LOADER).unlink()
        self.assertEqual(own.prove(self.d, self.cfg, b"x")[0], [f"no {own.LOADER}: the image was not packed; run make image again"])


class NothingProves(unittest.TestCase):
    setUp, record = Prove.setUp, Prove.record

    def test_empty_failed_and_dead_builds_prove_nothing(self):
        self.record("")
        self.assertIsNone(own.prove(self.d, self.cfg, b"x")[1], "an empty record")
        (self.d / own.RECORD).write_text("")
        self.assertIsNone(own.prove(self.d, self.cfg, b"x")[1], "a record with nothing in it")
        self.record("a,c")
        self.assertIsNone(own.prove(self.d, self.cfg, b"x")[1], "a build of other features")
        self.record("a,b,nonos-smp")
        (self.d / own.KERNEL).unlink()
        self.assertIsNone(own.prove(self.d, self.cfg, b"x")[1], "no kernel packed")


class Command(unittest.TestCase):
    def run_own(self, *args, env=None):
        return subprocess.run([sys.executable, str(ROOT / "tools/nonos-own-image"), *args], capture_output=True,
                              text=True, timeout=120, env=dict(os.environ, **(env or {})))

    def test_check_refuses_with_exit_one_and_passes_with_zero(self):
        r = self.run_own("check", "--features", BASE + ",nonos-capsule-nsh-front")
        self.assertEqual(r.returncode, 1)
        self.assertIn("make image: refused:", r.stdout)
        r = self.run_own("check", "--features", BASE)
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("make image: 4 features, no kernel guard refuses them", r.stdout)
        r = self.run_own("check", "--features", BASE, env={"NONOS_SMP": "0"})
        self.assertIn("make image: 3 features", r.stdout)

    def test_a_config_file_that_is_missing_or_unreadable_is_named(self):
        r = self.run_own("check", "--config", "no/such/config")
        self.assertEqual(r.returncode, 1)
        self.assertIn("make image: missing no/such/config: run make menu first", r.stderr)
        with tempfile.NamedTemporaryFile("w", suffix=".cfg", delete=False) as f:
            f.write("garbage\n")
        self.addCleanup(os.unlink, f.name)
        r = self.run_own("check", "--config", f.name)
        self.assertEqual(r.returncode, 1)
        self.assertIn("line 1: not NAME := VALUE", r.stderr)


if __name__ == "__main__":
    unittest.main()
