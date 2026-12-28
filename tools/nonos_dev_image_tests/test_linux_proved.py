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

"""Every Linux program the store lays is proved for the bytes it packs before
the image is written (tools/nonos_seal/linux_proved.py), with the real store
list and catalogue: a program whose trailer or manifest does not prove what is
packed stops the seal and is named, so an image with a program the kernel
would refuse at its first run is never written."""

import json
import os
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import capsules, linux_proved, store  # noqa: E402

OUT = "/built"


def catalogue():
    return json.loads((ROOT / "tools/nix/capsules.json").read_text())


def entries():
    """The store entries the seal resolves for the linux group, as it does,
    from the root of the tree, where the seal runs."""
    here = os.getcwd()
    os.chdir(ROOT)
    try:
        with mock.patch.object(capsules, "DEVELOPMENT", False), \
                mock.patch.object(store, "zoneinfo_entries", return_value=[]):
            return store.store_entries({"demo": False, "media": False, "linux": True}, OUT, "/linux-out",
                                       catalogue(), set(), "/out")
    finally:
        os.chdir(here)


class Tools:
    sign, enroll = "capsule-sign", "enroll"


class Step:
    """The commands of the seal, each answered as it would be: those that
    name a file in `refused` fail."""

    def __init__(self, refused=(), target="x86_64-unknown-linux-musl"):
        self.refused, self.ran, self.target = set(refused), [], target

    def run(self, *cmd, may_fail=False, capture=False):
        self.ran.append(cmd)
        refused = any(r in str(c) for c in cmd for r in self.refused)
        if refused and not may_fail:
            raise AssertionError(f"a failing command not allowed to fail: {cmd}")
        if capture and cmd[1] == "verify-manifest":
            return f"manifest m verifies\n  namespace              n\n  target_triple          {self.target}"
        return None if refused else "ok"


class LinuxProved(unittest.TestCase):
    def setUp(self):
        self.entries = entries()
        self.programs = linux_proved.programs(self.entries)

    def test_every_linux_program_of_the_store_is_found_with_its_proofs(self):
        paths = [p[0] for p in self.programs]
        self.assertIn("/linux/usr/bin/perl", paths)
        self.assertIn("/linux/usr/bin/python3", paths)
        perl = next(p for p in self.programs if p[0] == "/linux/usr/bin/perl")
        self.assertEqual(perl[1], f"{OUT}/linux-userland-perl/userland_perl")
        self.assertEqual(perl[2:], ("nonos-data/trust/capsules/userland_perl.zk_trailer.bin",
                                    "nonos-data/trust/capsules/userland_perl.nonos_id_cert.bin",
                                    "nonos-data/trust/capsules/userland_perl.manifest.bin"))
        self.assertFalse(any(p[0].endswith(linux_proved.TRAILER) for p in self.programs))

    def test_each_is_proved_for_the_bytes_packed_under_the_root_the_kernel_embeds(self):
        step = Step()
        self.assertEqual(linux_proved.refusals(step, Tools, self.entries, catalogue(), OUT), [])
        verified = [c for c in step.ran if c[1] == "verify"]
        self.assertEqual(len(verified), len(self.programs))
        self.assertIn(("enroll", "verify", capsules.CAPSULE_ROOT,
                       f"0x0:{OUT}/linux-userland-perl/userland_perl:"
                       "nonos-data/trust/capsules/userland_perl.zk_trailer.bin"), verified)
        manifests = [c for c in step.ran if c[1] == "verify-manifest"]
        perl = next(c for c in manifests if any("userland_perl.manifest.bin" in x for x in c))
        self.assertEqual(perl[perl.index("--elf") + 1], f"{OUT}/linux-userland-perl/userland_perl")

    def test_a_trailer_that_does_not_prove_the_bytes_stops_the_seal_by_name(self):
        step = Step(refused={"userland_perl.zk_trailer.bin"})
        why = linux_proved.refusals(step, Tools, self.entries, catalogue(), OUT)
        self.assertEqual(why, [f"/linux/usr/bin/perl: its proof trailer does not prove the bytes packed "
                               f"({OUT}/linux-userland-perl/userland_perl)"])
        with self.assertRaises(SystemExit) as stop:
            linux_proved.require(Step(refused={"userland_perl.zk_trailer.bin"}), Tools, self.entries,
                                 catalogue(), OUT)
        self.assertIn("the image is not written", str(stop.exception))
        self.assertIn("/linux/usr/bin/perl", str(stop.exception))

    def test_a_manifest_that_does_not_name_the_bytes_stops_the_seal_by_name(self):
        why = linux_proved.refusals(Step(refused={"userland_perl.manifest.bin"}), Tools, self.entries,
                                    catalogue(), OUT)
        self.assertEqual(len(why), 1)
        self.assertIn("/linux/usr/bin/perl: its signed manifest does not name the bytes packed", why[0])

    def test_a_program_packed_from_bytes_no_capsule_was_built_as_is_refused(self):
        moved = [e.replace(f"{OUT}/linux-userland-perl/userland_perl", "/elsewhere/perl") for e in self.entries]
        why = linux_proved.refusals(Step(), Tools, moved, catalogue(), OUT)
        self.assertEqual(why, ["/linux/usr/bin/perl: packed from /elsewhere/perl, which no capsule of this "
                               "seal was built as"])

    def test_a_program_laid_without_its_manifest_is_refused(self):
        cut = list(self.entries)
        at = cut.index("/linux/usr/bin/perl.manifest.bin=nonos-data/trust/capsules/userland_perl.manifest.bin")
        del cut[at - 1:at + 1]
        why = linux_proved.refusals(Step(), Tools, cut, catalogue(), OUT)
        self.assertEqual(why, ["/linux/usr/bin/perl: its certificate and manifest are not both laid beside it"])

    def test_a_program_signed_for_a_target_the_kernel_refuses_stops_the_seal(self):
        why = linux_proved.refusals(Step(target="x86_64-unknown-linux-gnu"), Tools, self.entries,
                                    catalogue(), OUT)
        self.assertEqual(len(why), len(self.programs))
        perl = next(w for w in why if w.startswith("/linux/usr/bin/perl:"))
        self.assertIn("signed for x86_64-unknown-linux-gnu", perl)

    def test_the_targets_are_those_the_kernel_admits(self):
        self.assertTrue(linux_proved.admitted("x86_64-unknown-linux-musl", "x86_64-nonos-user"))
        self.assertTrue(linux_proved.admitted("x86_64-nonos-user", "x86_64-nonos-user"))
        self.assertFalse(linux_proved.admitted("aarch64-unknown-linux-musl", "x86_64-nonos-user"))
        self.assertFalse(linux_proved.admitted(None, "x86_64-nonos-user"))
        rule = (ROOT / "src/syscall/microkernel/capsule_verify/target.rs").read_text()
        for arch, linux in linux_proved.LINUX_OF.items():
            self.assertIn(f'"{arch}" => Some("{linux}"),', rule)
        self.assertEqual(rule.count('=> Some("'), len(linux_proved.LINUX_OF))

    def test_the_seal_proves_them_before_it_writes_the_image(self):
        text = (ROOT / "tools/nonos_seal/__main__.py").read_text()
        checked = text.index("linux_proved.require(step, tools, entries, capsules.catalogue(), capsules_out)")
        self.assertLess(text.index("entries = media.store_entries("), checked)
        self.assertLess(checked, text.index("img = media.usb("))


if __name__ == "__main__":
    unittest.main()
