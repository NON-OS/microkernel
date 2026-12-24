# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The seal installs the signed root of the boot aggregate into a release
kernel before it is enrolled and signed (tools/nonos_seal/signed_root.py): a
release profile without nonos-boot-aggregate is refused; a kernel without its
aggregate root, or a root not yet signed, stops the seal with what to do; with
both signatures the root is installed under the published key manifest, and
the kernel as built is kept for the second build to compare. A development
kernel is left as it is."""

import os
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import signed_root  # noqa: E402

RELEASE = {"profile": "standard", "release": True, "enabled": ["nonos-release", "nonos-boot-aggregate"]}


class Step:
    def __init__(self):
        self.ran = []

    def run(self, *cmd, **_):
        self.ran.append(cmd)


class Tools:
    enroll = "/bin/nonos-stark-enroll"


class SignedRoot(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.addCleanup(self.d.cleanup)
        base = Path(self.d.name)
        self.out, self.work = base / "kernel-out", base / "seal/work"
        self.out.mkdir()
        self.work.mkdir(parents=True)
        (self.out / "aggregate.root").write_bytes(bytes(32))
        self.elf = self.work / "kernel.elf"
        self.elf.write_bytes(b"\x7fELF as built")
        self.sigs = base / "seal/aggregate-root"
        self.step = Step()

    def install(self, cfg=RELEASE):
        signed_root.install(self.step, Tools, str(self.out), str(self.elf), str(self.work), cfg)

    def test_a_release_profile_without_the_aggregate_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "without nonos-boot-aggregate"):
            signed_root.require({"profile": "standard", "release": True, "enabled": ["nonos-release"]})
        signed_root.require(RELEASE)
        signed_root.require({"profile": "dev", "release": False, "enabled": []})

    def test_a_development_kernel_is_left_as_it_is(self):
        (self.work / signed_root.BUILT).write_bytes(b"stale")
        self.install({"enabled": ["nonos-boot-aggregate", "nonos-dev-twin"]})
        self.assertEqual(self.step.ran, [])
        self.assertEqual(signed_root.built(str(self.elf)), str(self.elf), "no stale copy is compared")

    def test_a_kernel_without_its_aggregate_root_stops_the_seal(self):
        (self.out / "aggregate.root").unlink()
        with self.assertRaisesRegex(SystemExit, "names no aggregate.root"):
            self.install()

    def test_a_root_not_yet_signed_stops_the_seal_saying_how_to_sign_it(self):
        with self.assertRaisesRegex(SystemExit, "signed aggregate root is missing.*aggregate-root sign"):
            self.install()
        self.assertEqual(self.step.ran, [(Tools.enroll, "aggregate-root", "bytes", str(self.out), "nonos-data/trust",
                                          str(self.elf), str(self.sigs / signed_root.BYTES))])

    def test_both_signatures_are_installed_under_the_published_manifest(self):
        self.sigs.mkdir(parents=True)
        (self.sigs / signed_root.ED25519).write_bytes(b"e")
        with self.assertRaises(SystemExit, msg="one signature is not enough"):
            self.install()
        (self.sigs / signed_root.MLDSA65).write_bytes(b"m")
        self.step.ran.clear()
        self.install()
        last = self.step.ran[-1]
        self.assertEqual(last[1:3], ("aggregate-root", "install"))
        self.assertEqual(last[-2:], ("--release", signed_root.MANIFEST))
        self.assertEqual(signed_root.built(str(self.elf)), str(self.work / signed_root.BUILT))
        self.assertEqual((self.work / signed_root.BUILT).read_bytes(), b"\x7fELF as built")


class Wired(unittest.TestCase):
    def test_every_release_profile_builds_the_aggregate_and_no_development_one_signs_it(self):
        import json
        profiles = json.loads((ROOT / "tools/nix/profiles.json").read_text())
        release = {k for k, v in profiles.items() if v["image"]["release"]}
        self.assertTrue(release)
        for name in release:
            self.assertTrue(signed_root.carries(profiles[name]["image"]), name)
        for name in set(profiles) - release:
            self.assertFalse(signed_root.carries(profiles[name]["image"]), name)

    def test_the_seal_installs_the_root_before_it_enrols_and_compares_the_kernel_as_built(self):
        chain = (ROOT / "tools/nonos_seal/chain.py").read_text()
        body = chain[chain.index("def kernel("):chain.index("def loader(")]
        self.assertLess(body.index("signed_root.install("), body.index('"kernel", elf, KERNEL_ROOT'))
        main = (ROOT / "tools/nonos_seal/__main__.py").read_text()
        self.assertIn("    signed_root.require(cfg)\n", main)
        self.assertIn("chain.kernel(step, tools, attr, work, cfg)", main)
        self.assertIn("verify.reproduced(step, attr, signed_root.built(elf),", main)


if __name__ == "__main__":
    unittest.main()
