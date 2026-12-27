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
"""The rehearsal of the release seal (tools/nonos_seal/rehearsal.py) on a
checkout made here, with git real and every other tool answered by a shell:
the steps run in order and say their result; the clone takes the version
commit and the throwaway anchor while the checkout keeps its own; the seal is
run again after each stop the owner answers; a stand-in floor is said to be
one; and the run fails when the checkout's status changed."""

import hashlib
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import rehearsal  # noqa: E402

ANCHOR = "nonos-data/trust/keys/nonos_trust_anchor_ed25519.pub"
DIGEST = "ab" * 32
AGG = "aggregate-root.bytes ta_ed.seed ta_ml.seed prefix"


def git(cwd, *args):
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, check=True).stdout


def checkout(d):
    files = {
        "VERSION": "0.9.3.5\n",
        "docs/release/0.9.4/README.md": "# 0.9.4\n",
        ANCHOR: "published anchor",
        rehearsal.KEY_MANIFEST: json.dumps({"version": 1, "keys": [
            {"key": "trust anchor ed25519", "kind": "ed25519", "public": ANCHOR,
             "sha256": hashlib.sha256(b"published anchor").hexdigest()},
            {"key": "elsewhere", "kind": "seed32", "public": ".keys/none.pub", "sha256": "00" * 32}]}),
        f"{rehearsal.POLICY}/nonos_trust_anchor.policy.bin": "published policy",
        rehearsal.FLOOR_PATHS: "# the families\n# [[path]]\n",
    }
    for rel, text in files.items():
        p = Path(d, rel)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    git(d, "init", "-q")
    git(d, "add", ".")
    git(d, "-c", "user.name=t", "-c", "user.email=t", "commit", "-qm", "base")


class Shell:
    """git runs; every other command answers from `answers`, keyed by the
    base name of the command and its first word, 0 and no output unless
    told; `effects` run in the clone as a command does."""

    def __init__(self, tree):
        self.tree = tree
        self.ran = []
        self.answers = {}
        self.seal = []
        self.effects = {}

    def __call__(self, cmd, cwd, env):
        if cmd[0] == "git":
            done = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
            return subprocess.CompletedProcess(cmd, done.returncode, done.stdout + done.stderr, "")
        word = next((w for w in cmd[1:] if not w.startswith("-") and w != "python3"), "")
        key = (os.path.basename(cmd[0]), word)
        self.ran.append((key, cmd, dict(env)))
        if key in self.effects:
            self.effects[key](cwd)
        if key == ("nix", "run"):
            rc, text = self.seal.pop(0) if self.seal else (0, "sealed standard in /out/standard\n")
            return subprocess.CompletedProcess(cmd, rc, text, "")
        if key == ("nix", "build"):
            return subprocess.CompletedProcess(cmd, 0, "/nix/store/x-tools\n", "")
        rc, text = self.answers.get(key, (0, ""))
        return subprocess.CompletedProcess(cmd, rc, text, "")

    def words(self):
        return [k for k, _, _ in self.ran]


def new_pub(tree):
    Path(tree, ANCHOR).write_text("throwaway anchor")


class Rehearsal(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.root = os.path.join(self.d.name, "checkout")
        self.scratch = os.path.join(self.d.name, "scratch")
        os.makedirs(self.root)
        os.makedirs(self.scratch)
        checkout(self.root)
        self.said = []
        self.sh = Shell(os.path.join(self.scratch, "tree"))
        self.sh.effects[("bash", "nonos-ci/scratch-trust-bootstrap.sh")] = new_pub

    def tearDown(self):
        self.d.cleanup()

    def rehearse(self, image=False, pcr4=(), keep=True):
        self.run_ = rehearsal.Run(self.root, self.scratch, "0.9.4", "standard", pcr4, sh=self.sh, say=self.said.append)
        return dict(rehearsal.rehearse(self.run_, image, keep))

    def tree(self, rel):
        return Path(self.scratch, "tree", rel)

    def test_host_steps_in_order(self):
        got = self.rehearse()
        names = [n for n, _ in rehearsal.HOST] + ["the checkout left as it was"]
        self.assertEqual(list(got), names)
        self.assertEqual([r.kind for r in got.values()], ["ok"] * len(names), self.said)
        self.assertTrue(all(line.startswith(f"[{i}/{len(names)}] ") for i, line in enumerate(self.said, 1)), self.said)

    def test_the_clone_takes_the_version_the_checkout_keeps_its_own(self):
        self.rehearse()
        self.assertEqual(self.tree("VERSION").read_text(), "0.9.4\n")
        self.assertEqual(git(self.tree("."), "log", "-2", "--format=%s"),
                         "Trust anchor of the release rehearsal\nRelease 0.9.4\n")
        self.assertEqual(Path(self.root, "VERSION").read_text(), "0.9.3.5\n")
        self.assertEqual(git(self.root, "status", "--porcelain"), "")

    def test_no_notes_no_release(self):
        os.remove(os.path.join(self.root, "docs/release/0.9.4/README.md"))
        git(self.root, "-c", "user.name=t", "-c", "user.email=t", "commit", "-qam", "no notes")
        got = self.rehearse()
        self.assertEqual(got["the version commit"].kind, "failed")
        self.assertIn("no release notes of 0.9.4", got["the version commit"].text)
        self.assertEqual(got["the host tools"].kind, "skipped")
        self.assertEqual(got["the checkout left as it was"].kind, "ok")

    def test_the_throwaway_anchor_is_the_one_published_in_the_clone(self):
        self.rehearse()
        manifest = json.loads(self.tree(rehearsal.KEY_MANIFEST).read_text())
        self.assertEqual(manifest["keys"][0]["sha256"], hashlib.sha256(b"throwaway anchor").hexdigest())
        self.assertEqual(manifest["keys"][1]["sha256"], "00" * 32)
        self.assertFalse(self.tree(f"{rehearsal.POLICY}/nonos_trust_anchor.policy.bin").exists())
        self.assertEqual(git(self.tree("."), "status", "--porcelain"), "", "the public keys are committed")
        self.assertIn(ANCHOR, git(self.tree("."), "show", "--name-only", "--format=", "HEAD"))
        self.assertIn(hashlib.sha256(b"published anchor").hexdigest(),
                      Path(self.root, rehearsal.KEY_MANIFEST).read_text())

    def test_keys_are_made_in_the_clone_by_the_ci_scripts(self):
        self.rehearse()
        made = [(k, e) for k, _, e in self.sh.ran if k[0] in ("bash", "openssl")]
        self.assertEqual([k for k, _ in made], [("bash", "nonos-ci/setup-signing-key.sh"),
                                                ("bash", "nonos-ci/scratch-trust-bootstrap.sh"), ("openssl", "req")])
        self.assertEqual(made[0][1]["NONOS_CI_TRUST_MODE"], "throwaway")
        self.assertEqual(made[1][1]["NONOS_SCRATCH_KEYS_ONLY"], "1")
        self.assertEqual(self.run_.env["SIGNING_KEY"], str(self.tree(".keys/signing_key_v1.bin")))

    def test_a_ceiling_that_differs_is_written(self):
        self.sh.answers[("python3", "scripts/check_image_ceiling.py")] = (1, "DIFFERS")
        got = self.rehearse()
        calls = [c for k, c, _ in self.sh.ran if k == ("python3", "scripts/check_image_ceiling.py")]
        self.assertIn("--write", [c[-1] for c in calls])
        self.assertEqual(got["the image capability ceiling"].kind, "failed", "the --regen after it still differs here")

    def test_the_dry_run_may_miss_only_the_floor(self):
        key = ("python3", "tools/nonos-release-dry-run")
        self.sh.answers[key] = (1, "[15/16] the rollback floor approval: missing: no floor.approval\n")
        self.assertEqual(self.rehearse()["the dry run of the seal"].kind, "ok")
        self.setUp()
        self.sh.answers[key] = (1, "[7/16] the host tools: missing: nothing\n")
        self.assertEqual(self.rehearse()["the dry run of the seal"].kind, "failed")

    def test_the_seal_runs_again_after_each_stop(self):
        resign = ("  the committed trust set no longer proves these programs; a release does not sign them anew unseen:\n"
                  "    vfs: built bytes differ\n    net: built bytes differ\n"
                  f"  To sign exactly these anew, seal again with NONOS_SEAL_RESIGN={DIGEST}\n")
        aggregate = f"  the signed aggregate root is missing: sign x with the trust anchor (nonos-stark-enroll aggregate-root sign {AGG}) and seal again\n"
        floor = f"  {rehearsal.FLOOR_REFUSED}:\n    no floor.approval\n"
        self.sh.seal = [(1, resign), (1, aggregate), (1, floor), (0, "sealed standard in /out/standard\n")]
        got = self.rehearse(image=True)
        result = got["the seal"]
        self.assertEqual(result.kind, "stand-in", result)
        for said in ("2 programs acknowledged", "the aggregate root signed", "the floor approvals signed",
                     "never measured"):
            self.assertIn(said, result.text)
        runs = [e for k, _, e in self.sh.ran if k == ("nix", "run")]
        self.assertEqual(len(runs), 4)
        self.assertNotIn("NONOS_SEAL_RESIGN", runs[0])
        self.assertEqual(runs[1]["NONOS_SEAL_RESIGN"], DIGEST)
        sign = [c for k, c, _ in self.sh.ran if k[1] == "aggregate-root"]
        self.assertEqual(sign[0][-4:], AGG.split())
        declared = self.tree(rehearsal.FLOOR_PATHS).read_text()
        self.assertEqual(declared.count("[[path]]\n"), 3, "the comment and two paths")
        self.assertIn('boot = "stick"', declared)
        self.assertIn('boot = "installed"', declared)
        approve = [c for k, c, _ in self.sh.ran if k == ("python3", "tools/nonos-policy-approve")][0]
        self.assertEqual(approve.count("--pcr4"), 1)

    def test_measured_pcr4_is_no_stand_in(self):
        a, b = "1" * 64, "2" * 64
        self.sh.seal = [(1, f"  {rehearsal.FLOOR_REFUSED}:\n"), (0, "sealed standard in /out/standard\n")]
        got = self.rehearse(image=True, pcr4=[f"pc:stick:{a}", f"pc:installed:{b}"])
        self.assertEqual(got["the seal"].kind, "ok", got["the seal"])
        declared = self.tree(rehearsal.FLOOR_PATHS).read_text()
        self.assertIn(f'pcr4 = "{a}"', declared)
        self.assertIn(f'pcr4 = "{b}"', declared)

    def test_an_unknown_stop_fails_and_the_image_steps_are_skipped(self):
        self.sh.seal = [(1, "  something else\n")]
        got = self.rehearse(image=True)
        self.assertEqual(got["the seal"].kind, "failed")
        self.assertIn("something else", got["the seal"].text)
        self.assertEqual(got["the image sums a user checks"].kind, "skipped")
        self.assertEqual(got["the checkout left as it was"].kind, "ok")

    def test_after_the_seal_no_capsule_awaits_it(self):
        self.sh.answers[("python3", "tools/nonos-preflight")] = (0, "preflight: note: browser PENDING 0x183d\n")
        got = self.rehearse(image=True)
        self.assertEqual(got["the configuration of every image"].kind, "ok")
        self.assertEqual(got["no capsule awaiting the seal"].kind, "failed")
        self.assertIn("browser PENDING", got["no capsule awaiting the seal"].text)

    def test_the_production_check_runs_on_the_sealed_set(self):
        key = ("python3", "tools.nonos_seal.stale")
        self.sh.answers[key] = (1, "stale: vfs: built bytes differ\nstale: 1 enrolled programs the committed trust set no longer proves\n")
        got = self.rehearse(image=True)
        self.assertEqual(got["the production check on the sealed trust set"].kind, "failed")
        cmd = [c for k, c, _ in self.sh.ran if k == key][0]
        self.assertIn("--enrolled", cmd)
        self.assertEqual(cmd[-1], "/nix/store/x-tools/bin/capsule-sign")

    def test_a_stop_answered_once_is_not_answered_again(self):
        stop = (1, f"  {rehearsal.FLOOR_REFUSED}:\n")
        self.sh.seal = [stop, stop]
        self.assertEqual(self.rehearse(image=True)["the seal"].kind, "failed")

    def test_a_changed_checkout_fails_the_run(self):
        self.sh.effects[("python3", "tools/nonos-preflight")] = lambda cwd: Path(self.root, "VERSION").write_text("x\n")
        got = self.rehearse()
        self.assertEqual(got["the checkout left as it was"].kind, "failed")
        self.assertIn("VERSION", got["the checkout left as it was"].text)

    def test_the_clone_goes_unless_kept(self):
        self.rehearse(keep=False)
        self.assertFalse(self.tree(".").exists())

    def test_the_run_refuses_to_work_inside_the_checkout(self):
        with self.assertRaises(SystemExit):
            rehearsal.main(["--no-image", "--scratch", str(ROOT / "target" / "rehearsal")])

    def test_the_run_takes_no_directory_that_holds_files(self):
        with tempfile.TemporaryDirectory() as d:
            kept = Path(d, "kept")
            kept.write_text("mine\n")
            with self.assertRaises(SystemExit):
                rehearsal.main(["--no-image", "--scratch", d])
            self.assertEqual(kept.read_text(), "mine\n")

    def test_pcr4_is_checked(self):
        with self.assertRaises(SystemExit):
            rehearsal.main(["--no-image", "--pcr4", "pc:usb:" + "1" * 64])


if __name__ == "__main__":
    unittest.main()
