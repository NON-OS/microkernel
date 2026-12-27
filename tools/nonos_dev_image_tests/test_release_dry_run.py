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
"""The dry run of the release seal (tools/nonos_seal/dry_run.py) on a tree
made here and a shell that answers for the tools: a tree ready in every step
passes; the run stops at the first missing step and, asked to, judges them
all in order; each step says what is missing in its own sentence; the
throwaway keys go to the scratch directory and the tree is left as it was."""

import json
import os
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import dry_run, keys  # noqa: E402

POLICY = "nonos-data/trust/policy"


class Shell:
    """The tools the steps run, each answering 0 unless told otherwise."""

    def __init__(self):
        self.fail = {}
        self.out = {}
        self.ran = []

    def __call__(self, *cmd):
        word = next((w for w in cmd[1:] if not w.startswith("-") and "/" not in w), "")
        key = (os.path.basename(cmd[0]), word)
        self.ran.append(key)
        rc = self.fail.get(key, self.fail.get(os.path.basename(cmd[0]), 0))
        return subprocess.CompletedProcess(cmd, rc, self.out.get(key, ""), "refused" if rc else "")


def tree(d):
    """A checkout every step finds ready: a release profile with the boot
    aggregate, its catalogue and keys, the image ceiling the catalogue
    regenerates, a current boot-root record and a floor approval."""
    files = {
        "VERSION": "0.9.4\n",
        "docs/release/0.9.4.md": "# 0.9.4\n",
        "nonos.toml": 'profile = "standard"\n',
        "tools/nix/profiles.json": json.dumps({
            "standard": {"image": {"release": True, "enabled": ["nonos-boot-aggregate", "nonos-capsule-vfs"]}},
            "dev": {"image": {"release": False, "enabled": []}},
            "hardened": {"image": {"release": True, "enabled": ["nonos-boot-aggregate"]}},
        }),
        "tools/nix/config.nix": '  hardened = {\n    loader = "production";\n  };\n  standard = {\n    loader = "standard";\n  };\n',
        "tools/nix/capsules.json": json.dumps([{
            "slug": "vfs", "feature": "nonos-capsule-vfs", "dev_only": False, "caps_ceiling": "0x3",
            "pub_ed25519": "nonos-data/trust/keys/vfs_ed25519.pub", "pub_mldsa65": "nonos-data/trust/keys/vfs_mldsa65.pub",
        }]),
        "src/capabilities/types/defs.rs": "Read = 1 << 0,\nWrite = 1 << 1,\n",
        "scripts/baselines/unsealed.txt": "# waiting\n",
        "nonos-data/trust/keys/vfs_ed25519.pub": "e",
        "nonos-data/trust/keys/vfs_mldsa65.pub": "m",
        "nonos-stark-enroll/src/main.rs": "aggregate-root bytes ... aggregate-root install",
        "tools/nonos_seal/chain.py": "signed_root.install(step, tools, out, elf, work, cfg)",
    }
    for rel, text in files.items():
        p = Path(d, rel)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    pol = Path(d, POLICY)
    pol.mkdir(parents=True, exist_ok=True)
    (pol / "image_capability_ceiling.bin").write_bytes(struct.pack("<Q", 3))
    (pol / "bootloader_attest_root.bin").write_bytes(b"L" * 32)
    (pol / "boot_root.approval").write_bytes(b"L" * 32 + b"\0" * 72)
    (pol / "floor.approval").write_bytes(b"F")
    tools = Path(d, "hosttools/bin")
    tools.mkdir(parents=True)
    for t in dry_run.TOOLS:
        (tools / t).write_text("#!/bin/sh\n")
        (tools / t).chmod(0o755)


class DryRun(unittest.TestCase):
    def setUp(self):
        self.saved = {k: getattr(keys, k) for k in ("SIGNING_KEY", "MLDSA_PREFIX", "TA_SEEDS", "DEVICE_POLICY",
                                                     "OPERATOR_SEED", "ENROLL_KEY", "DB_KEY", "DB_CERT")}
        self.dir = tempfile.TemporaryDirectory()
        self.scratch = tempfile.TemporaryDirectory()
        tree(self.dir.name)
        self.sh = Shell()
        which = mock.patch.object(dry_run.shutil, "which", side_effect=lambda n: f"/usr/bin/{n}")
        which.start()
        self.addCleanup(which.stop)

    def tearDown(self):
        for k, v in self.saved.items():
            setattr(keys, k, v)
        self.dir.cleanup()
        self.scratch.cleanup()

    def run_(self, keep_going=True, **kw):
        run = dry_run.Run(self.dir.name, tools=os.path.join(self.dir.name, "hosttools"),
                          scratch=self.scratch.name, sh=self.sh, **kw)
        said = []
        return run, dry_run.judge(run, keep_going, said.append), said

    def path(self, rel):
        return Path(self.dir.name, rel)

    def missing(self, **kw):
        return [name for name, _ in self.run_(**kw)[1]]

    def why(self, step, **kw):
        found = dict(self.run_(**kw)[1])
        self.assertIn(step, found, f"{step} was found ready")
        return found[step]

    def test_a_tree_ready_in_every_step_passes(self):
        run, missing, said = self.run_()
        self.assertEqual(missing, [])
        self.assertEqual(len([s for s in said if s.startswith("[")]), len(dry_run.STEPS))
        self.assertTrue(all(s.endswith(": ready") for s in said if s.startswith("[")))

    def test_the_run_stops_at_the_first_missing_step_unless_asked_to_go_on(self):
        self.sh.out[("git", "status")] = " M src/lib.rs\n"
        self.path(f"{POLICY}/floor.approval").unlink()
        run, missing, said = self.run_(keep_going=False)
        self.assertEqual([m[0] for m in missing], ["a committed tree"])
        self.assertEqual(len(said), 1)
        self.assertIn("src/lib.rs", said[0])
        self.assertEqual(self.missing(), ["a committed tree", "the rollback floor approval"])

    def test_another_version_or_none_of_its_notes_is_missing(self):
        self.assertIn("set it to 0.9.5", self.why("the version named", version="0.9.5"))
        self.path("docs/release/0.9.4.md").unlink()
        self.assertIn("release notes of 0.9.4", self.why("the version named"))

    def test_a_development_profile_is_never_sealed_for_release(self):
        self.assertIn("development loader", self.why("a release profile", profile="dev"))
        self.assertIn("not a profile", self.why("a release profile", profile="nope"))

    def test_an_image_ceiling_the_catalogue_does_not_regenerate_is_missing(self):
        self.path(f"{POLICY}/image_capability_ceiling.bin").write_bytes(struct.pack("<Q", 1))
        self.assertIn("check_image_ceiling.py --regen", self.why("the image capability ceiling"))

    def test_a_private_key_in_the_checkout_is_missing(self):
        self.sh.out[("git", "status")] = "?? .keys/nonos_trust_anchor_ed25519.seed\n"
        self.assertIn(".keys/nonos_trust_anchor_ed25519.seed", self.why("no private key in the checkout"))

    def test_the_published_key_manifest_is_no_private_key(self):
        self.sh.out[("git", "status")] = " M nonos-data/trust/keys/key-manifest.json\n"
        self.assertNotIn("no private key in the checkout", dict(self.run_()[1]))
        self.sh.out[("git", "status")] = "?? nonos-data/trust/keys/key-manifest.seed\n"
        self.assertIn("key-manifest.seed", self.why("no private key in the checkout"))

    def test_a_failing_preflight_is_missing_and_a_pending_grant_is_noted(self):
        self.sh.out[(Path(sys.executable).name, "tools")] = ""
        self.sh.fail[Path(sys.executable).name] = 1
        self.assertIn("nonos-preflight --profile standard fails", self.why("the configuration of every image"))

    def test_a_host_tool_not_built_is_missing(self):
        self.path("hosttools/bin/sign-kernel").unlink()
        self.assertIn("sign-kernel is not in", self.why("the host tools"))

    def test_the_throwaway_keys_go_to_scratch_and_the_tree_is_left_as_it_was(self):
        before = sorted(p for p in self.path("").rglob("*"))
        run, missing, _ = self.run_()
        self.assertEqual(missing, [])
        self.assertEqual(sorted(p for p in self.path("").rglob("*")), before)
        for p in (keys.SIGNING_KEY, keys.DEVICE_POLICY, keys.ENROLL_KEY, keys.TA_SEEDS["ed25519"]):
            self.assertTrue(p.startswith(self.scratch.name), p)
        self.assertFalse(self.path(".keys").exists())

    def test_a_signature_the_throwaway_anchor_cannot_make_is_missing(self):
        self.sh.fail[("capsule-sign", "sign-id-cert")] = 1
        self.assertIn("sign-id-cert fails", self.why("the trust anchor signs with both keys"))
        self.sh.fail = {("capsule-sign", "verify-cert"): 1}
        self.assertIn("verify-cert fails", self.why("the trust anchor signs with both keys"))

    def test_a_shipped_capsule_without_its_publisher_keys_is_missing(self):
        self.path("nonos-data/trust/keys/vfs_mldsa65.pub").unlink()
        self.assertIn("publisher keys of vfs", self.why("a trust set for each capsule signed"))
        self.path("nonos-data/trust/keys/vfs_mldsa65.pub").write_text("m")
        self.path("scripts/baselines/unsealed.txt").write_text("vfs\n")
        run, missing, said = self.run_()
        self.assertEqual(missing, [])
        self.assertIn("  note: this seal writes the first trust sets of vfs", said)

    def test_a_release_kernel_without_the_signed_aggregate_root_is_missing(self):
        profiles = json.loads(self.path("tools/nix/profiles.json").read_text())
        profiles["standard"]["image"]["enabled"] = ["nonos-capsule-vfs"]
        self.path("tools/nix/profiles.json").write_text(json.dumps(profiles))
        self.assertIn("without nonos-boot-aggregate", self.why("the boot aggregate root signed for release"))
        profiles["standard"]["image"]["enabled"] += ["nonos-boot-aggregate"]
        self.path("tools/nix/profiles.json").write_text(json.dumps(profiles))
        self.sh.fail[("nonos-stark-enroll", "aggregate-root")] = 1
        self.assertIn("aggregate-root bytes fails", self.why("the boot aggregate root signed for release"))
        self.sh.fail = {}
        self.path("tools/nonos_seal/chain.py").write_text("")
        self.assertIn("installs no signed aggregate root", self.why("the boot aggregate root signed for release"))

    def test_a_kernel_sign_kernel_refuses_is_missing(self):
        self.sh.fail["sign-kernel"] = 1
        self.assertIn("sign-kernel fails", self.why("the kernel signed with both keys"))

    def test_a_stale_boot_root_record_is_signed_again_or_missing(self):
        self.path(f"{POLICY}/bootloader_attest_root.bin").write_bytes(b"N" * 32)
        run, missing, said = self.run_()
        self.assertEqual(missing, [])
        self.assertTrue(any("boot-root record is stale" in s for s in said))
        self.sh.fail[Path(sys.executable).name] = 1
        self.assertIn("boot-root fails", self.why("the boot-root record"))

    def test_a_production_loader_needs_a_secure_boot_signer(self):
        with mock.patch.object(dry_run.shutil, "which", side_effect=lambda n: None if "sign" in n else "/bin/x"):
            self.assertIn("neither is on this machine", self.why("Secure Boot for a production loader",
                                                                  profile="hardened"))
            self.assertNotIn("Secure Boot for a production loader", self.missing())

    def test_release_media_without_a_floor_approval_are_missing(self):
        self.path(f"{POLICY}/floor.approval").unlink()
        self.assertIn("record each path's PCR 4", self.why("the rollback floor approval"))

    def test_the_second_build_needs_nix(self):
        with mock.patch.object(dry_run.shutil, "which", side_effect=lambda n: None if n == "nix" else "/bin/x"):
            self.assertIn("nix is not on this machine", self.why("the second build the seal compares"))

    def test_the_steps_run_in_the_order_the_seal_runs_them(self):
        names = [n for n, _ in dry_run.STEPS]
        order = ["a committed tree", "the image capability ceiling", "the host tools",
                 "the trust anchor signs with both keys", "the boot aggregate root signed for release",
                 "the kernel signed with both keys", "the boot-root record", "the rollback floor approval",
                 "the second build the seal compares"]
        self.assertEqual([n for n in names if n in order], order)


class CeilingWrite(unittest.TestCase):
    """scripts/check_image_ceiling.py --write puts the regenerated bytes in
    the trust set, the step the release signer took by hand (release-day.md,
    step 4), and --regen then finds them the regenerated ones."""

    def test_the_regenerated_bytes_are_written(self):
        with tempfile.TemporaryDirectory() as d:
            for rel, text in (("tools/nix/capsules.json", json.dumps([{"caps_ceiling": "0x5"}, {"caps_ceiling": "0x100"}])),
                              ("src/capabilities/types/defs.rs", "")):
                Path(d, rel).parent.mkdir(parents=True, exist_ok=True)
                Path(d, rel).write_text(text)
            blob = Path(d, POLICY, "image_capability_ceiling.bin")
            blob.parent.mkdir(parents=True)
            blob.write_bytes(bytes(8))
            script = str(ROOT / "scripts/check_image_ceiling.py")
            regen = [sys.executable, script, "--regen"]
            self.assertEqual(subprocess.run(regen, cwd=d, capture_output=True).returncode, 1)
            wrote = subprocess.run([sys.executable, script, "--write"], cwd=d, capture_output=True, text=True)
            self.assertEqual(wrote.returncode, 0, wrote.stderr)
            self.assertEqual(blob.read_bytes(), (0x105).to_bytes(8, "little"))
            self.assertEqual(subprocess.run(regen, cwd=d, capture_output=True).returncode, 0)


if __name__ == "__main__":
    unittest.main()


class SlotLayout(unittest.TestCase):
    def test_the_stand_in_slot_is_the_one_the_kernel_carries(self):
        text = (ROOT / "src/security/boot_aggregate/signed.rs").read_text()
        self.assertIn('pub const UNSIGNED: [u8; MARK_LEN] = *b"%s";' % dry_run.UNSIGNED_MARK.decode(), text)
        for name, n in (("RECORD_LEN", 136), ("ED25519_SIG_LEN", 64), ("MLDSA65_SIG_LEN", 3309), ("MARK_LEN", 16)):
            self.assertIn(f"pub const {name}: usize = {n};", text)
        self.assertEqual(dry_run.SLOT_LEN, 16 + 136 + 64 + 3309)
