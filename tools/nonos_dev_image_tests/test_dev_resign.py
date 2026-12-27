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

"""The test image (tools/nonos-test-image, a development image) carries every
sealed Linux program, /bin/qwenchat among them, under proofs its own seal
writes with the throwaway keys of its copy, never the committed ones a program
changed since the last release no longer matches. A release seal makes no
key: it signs with the release signer's or stops."""

import json
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import capsules, keys  # noqa: E402

PROOFS = (".nonos_id_cert.bin", ".manifest.bin", ".zk_trailer.bin")


def catalogue():
    return json.loads((ROOT / "tools/nix/capsules.json").read_text())


class DevResign(unittest.TestCase):
    def test_every_proof_the_store_ships_is_one_the_seal_writes(self):
        signed = {e[k] for e in catalogue() for k in ("cert", "manifest", "trailer")}
        groups = json.loads((ROOT / "tools/nix/store.json").read_text())
        shipped = [x["file"] for g in groups.values() for x in g if x["file"].endswith(PROOFS)]
        self.assertIn("nonos-data/trust/capsules/userland_qwenchat.manifest.bin", shipped)
        self.assertEqual([f for f in shipped if f not in signed], [])

    def test_the_seal_signs_each_program_for_the_bytes_it_built(self):
        qwen = next(e for e in catalogue() if e["slug"] == "linux-userland-qwenchat")
        step = mock.Mock()
        step.run.return_value = "id"
        with mock.patch.object(capsules, "catalogue", return_value=[qwen]), \
                mock.patch.object(capsules, "policy"), \
                mock.patch.object(capsules, "enrolled", return_value=False), \
                mock.patch.object(keys, "require"), mock.patch.object(keys, "stage"):
            capsules.seal(step, mock.Mock(sign="capsule-sign", enroll="enroll"), "/built", False)
        signed = [c.args for c in step.run.call_args_list if c.args[1:2] == ("sign-manifest",)]
        self.assertEqual(len(signed), 1)
        args = signed[0]
        self.assertEqual(args[args.index("--elf") + 1], "/built/linux-userland-qwenchat/userland_qwenchat")
        self.assertEqual(args[args.index("--out") + 1], qwen["manifest"])
        enroll = [c.args for c in step.run.call_args_list if c.args[1:2] == ("capsules",)]
        self.assertIn(f"0x0:/built/linux-userland-qwenchat/userland_qwenchat:{qwen['trailer']}", enroll[0])

    def test_the_copy_makes_a_key_for_every_publisher_the_catalogue_names(self):
        boot = (ROOT / "nonos-ci/scratch-trust-bootstrap.sh").read_text()
        loop = boot.index('json.load(open("tools/nix/capsules.json"))')
        self.assertLess(loop, boot.index('if [ "${NONOS_SCRATCH_KEYS_ONLY:-0}" = "1" ]; then'))
        trust = (ROOT / "tools/nonos_dev_image/trust.py").read_text()
        self.assertIn('"NONOS_SCRATCH_KEYS_ONLY": "1"', trust)
        self.assertIn("copy = paths.TREE", trust)
        pubs = {e["seed_ed25519"] for e in catalogue() if e["slug"].startswith("linux-userland-")}
        self.assertEqual(pubs, {".keys/linux_userland_publisher_ed25519.seed"})

    def test_a_release_seal_makes_no_key(self):
        qwen = next(e for e in catalogue() if e["slug"] == "linux-userland-qwenchat")
        step = mock.Mock()
        with mock.patch("os.path.isfile", return_value=False), self.assertRaises(SystemExit) as stop:
            capsules.sign(step, mock.Mock(sign="capsule-sign"), "/built", qwen)
        self.assertIn("the release signer holds them", str(stop.exception))
        step.run.assert_not_called()
        # The rehearsal makes throwaway keys in a clone of its own; no module of
        # the seal imports it, so the seal cannot reach that step.
        for path in sorted((ROOT / "tools/nonos_seal").glob("*.py")):
            if path.name != "rehearsal.py":
                self.assertNotIn("scratch-trust-bootstrap", path.read_text(), path.name)
                self.assertNotRegex(path.read_text(), r"import.*\brehearsal\b", path.name)


if __name__ == "__main__":
    unittest.main()
