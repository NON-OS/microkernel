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

"""The release gate on the rollback floor's approvals (NKA-2026-006): the
seal's media step and nonos-release-floor-check run one check. A release
image without approvals, with approvals a development scratch key signed, or
without an entry for a declared platform family and boot path is refused; a
complete file signed with the release key is accepted; a development profile
is not gated. The keys and the ESP are made for each test."""

import importlib.machinery
import importlib.util
import os
import sys
import tempfile
import unittest

from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric import ec, utils

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS = os.path.dirname(HERE)
sys.path.insert(0, TOOLS)

from nonos_policy import floor  # noqa: E402
from nonos_seal import floor_gate  # noqa: E402

STICK = bytes.fromhex("36b2e5f0247606ecbba0ed6639c5a960d346e5f6a6ac26ce7df053b10b36685d")
INSTALLED = bytes.fromhex("2f0b5fb11cccb3d6f8fe93aec3ebd0cab2928f1ddcbad8c5c4dad1ff02f973d3")
PATHS = f'''
[[path]]
family = "qemu-ovmf-x86_64"
boot = "stick"
pcr4 = "{STICK.hex()}"

[[path]]
family = "qemu-ovmf-x86_64"
boot = "installed"
pcr4 = "{INSTALLED.hex()}"
'''


def raw(key):
    n = key.public_key().public_numbers()
    return n.x.to_bytes(32, "big") + n.y.to_bytes(32, "big")


def signer(key):
    def sign(digest):
        r, s = utils.decode_dss_signature(key.sign(digest, ec.ECDSA(utils.Prehashed(hashes.SHA256()))))
        return r.to_bytes(32, "big"), s.to_bytes(32, "big")
    return sign


def standalone():
    path = os.path.join(TOOLS, "nonos-release-floor-check")
    loader = importlib.machinery.SourceFileLoader("nonos_release_floor_check", path)
    spec = importlib.util.spec_from_loader(loader.name, loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


class ReleaseFloorGate(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = self.tmp.name
        self.release = ec.generate_private_key(ec.SECP256R1())
        self.key = os.path.join(self.dir, "device_policy_p256.pub")
        with open(self.key, "wb") as f:
            f.write(raw(self.release))
        self.paths = os.path.join(self.dir, "floor_paths.toml")
        with open(self.paths, "w") as f:
            f.write(PATHS)
        self.esp = os.path.join(self.dir, "esp")
        os.makedirs(os.path.join(self.esp, "EFI/nonos"))

    def tearDown(self):
        self.tmp.cleanup()

    def place(self, data):
        with open(os.path.join(self.esp, floor_gate.ESP_APPROVAL), "wb") as f:
            f.write(data)

    def refused(self):
        with self.assertRaises(SystemExit) as stop:
            floor_gate.require(self.esp, True, self.paths, self.key)
        self.assertIn("release media refused", str(stop.exception))
        self.assertEqual(standalone().main(["--esp", self.esp, "--paths", self.paths, "--key", self.key]), 1)
        return str(stop.exception)

    def test_a_release_image_without_floor_approval_is_refused(self):
        self.assertIn("no floor.approval", self.refused())

    def test_a_file_a_development_key_signed_is_refused_for_release(self):
        scratch = ec.generate_private_key(ec.SECP256R1())
        self.place(floor.approvals(signer(scratch), [STICK, INSTALLED], dev=True))
        self.assertIn("development file (NONOSFD1)", self.refused())
        self.place(floor.approvals(signer(scratch), [STICK, INSTALLED]))
        self.assertIn("does not verify against the release policy key", self.refused())

    def test_a_declared_path_without_an_entry_is_refused(self):
        self.place(floor.approvals(signer(self.release), [STICK]))
        why = self.refused()
        self.assertIn(f"qemu-ovmf-x86_64 installed: no valid NV_Increment approval for PCR 4 {INSTALLED.hex()}", why)
        self.assertNotIn("qemu-ovmf-x86_64 stick", why)

    def test_start_entries_are_asked_for_and_replace_no_declared_path(self):
        plain = floor.approvals(signer(self.release), [STICK, INSTALLED])
        self.assertEqual(len(plain), 8 + 6 * 100, "none unless asked for")
        both = floor.approvals(signer(self.release), [STICK, INSTALLED], starts=True)
        self.assertEqual(len(both), 8 + 9 * 100)
        self.place(both)
        floor_gate.require(self.esp, True, self.paths, self.key)
        self.place(floor.approvals(signer(self.release), [STICK], starts=True))
        self.assertIn("qemu-ovmf-x86_64 installed: no valid NV_Increment", self.refused())

    def test_an_entry_nobody_declared_is_refused(self):
        sign, other = signer(self.release), bytes([7]) * 32
        for starts in (False, True):
            self.place(floor.approvals(sign, [STICK, INSTALLED, other], starts=starts))
            self.assertIn("entry 6: NV_Increment for no declared boot path and no start", self.refused())
        # A start approval under the command of another is none.
        good = floor.approvals(sign, [STICK, INSTALLED])
        policy = floor.start(floor.TPM_CC_NV_WRITE_LOCK)
        self.place(good + floor.entry(floor.TPM_CC_NV_WRITE, policy, *sign(floor.a_hash(policy))))
        self.assertIn("entry 6: NV_Write for no declared", self.refused())

    def test_the_start_policies_are_the_ones_the_loader_asks(self):
        # The same values stand in boot_proofs, floor_start_tests.rs.
        self.assertEqual([floor.start(cc)[:8].hex() for cc in floor.COMMANDS],
                         ["0cdb3e65693b6a8a", "b7afecee9bf7bcbd", "db98cee123fbe8ce"])

    def test_a_complete_file_the_release_key_signed_is_accepted(self):
        self.place(floor.approvals(signer(self.release), [STICK, INSTALLED]))
        self.assertEqual(floor_gate.problems(self.esp, self.paths, self.key), [])
        floor_gate.require(self.esp, True, self.paths, self.key)
        self.assertEqual(standalone().main(["--esp", self.esp, "--paths", self.paths, "--key", self.key]), 0)

    def test_a_development_profile_is_not_gated(self):
        missing = os.path.join(self.dir, "absent")
        self.assertIsNone(floor_gate.require(self.esp, False, missing, missing))

    def test_a_release_that_declares_nothing_is_refused(self):
        with open(self.paths, "w") as f:
            f.write("# no paths\n")
        self.place(floor.approvals(signer(self.release), [STICK, INSTALLED]))
        self.assertIn("declares no platform family", self.refused())

    def test_a_family_without_both_paths_is_refused_as_malformed(self):
        with open(self.paths, "w") as f:
            f.write(PATHS.split("[[path]]")[0] + "[[path]]" + PATHS.split("[[path]]")[1])
        with self.assertRaises(ValueError):
            floor_gate.problems(self.esp, self.paths, self.key)


if __name__ == "__main__":
    unittest.main()
