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
"""tools/nonos-dev-floor-approve refuses before it signs anything: a tree
nonos-dev-image did not make, a profile whose configuration is a release,
an image not built, a scratch key other than the one the copy's build
pinned, and the checkout's own key. A development configuration with its
image and its pinned scratch key is admitted. Nothing here builds, signs or
boots; the configuration is given, and the keys are made with openssl in a
temporary tree."""

import importlib.machinery
import importlib.util
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(os.path.dirname(HERE), "nonos-dev-floor-approve")
PINNED = "nonos-data/trust/policy/device_policy_p256.pub"


def load():
    loader = importlib.machinery.SourceFileLoader("nonos_dev_floor_approve", TOOL)
    spec = importlib.util.spec_from_loader("nonos_dev_floor_approve", loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


def key(path):
    """A P-256 key at `path`, and its public x || y."""
    path.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["openssl", "ecparam", "-name", "prime256v1", "-genkey", "-noout", "-out", str(path)],
                   check=True, capture_output=True)
    der = subprocess.run(["openssl", "ec", "-in", str(path), "-pubout", "-outform", "DER"],
                         check=True, capture_output=True).stdout
    return der[-64:]


def pin(tree, public):
    (tree / PINNED).parent.mkdir(parents=True, exist_ok=True)
    (tree / PINNED).write_bytes(public)


DEV = {"name": "qemu-dev", "release": False, "features": ["nonos-dev-attest", "nonos-dev-twin"]}
RELEASE = {"name": "standard", "release": True, "features": ["nonos-release"]}


class Refusals(unittest.TestCase):
    def setUp(self):
        self.t = load()
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name) / "root"
        self.tree = self.root / "target/dev/tree"
        (self.tree / ".git").mkdir(parents=True)

    def tearDown(self):
        self.dir.cleanup()

    def image(self, name):
        img = self.tree / "target/release" / name / "nonos.img"
        img.parent.mkdir(parents=True, exist_ok=True)
        img.write_bytes(b"\0")
        return img

    def refused(self, fn, *args, **kw):
        with self.assertRaises(SystemExit) as e:
            fn(*args, **kw)
        self.assertIn("nothing signed", str(e.exception))
        return str(e.exception)

    def test_a_tree_nonos_dev_image_did_not_make_is_refused(self):
        (self.tree / ".git").rmdir()
        self.refused(self.t.dev_image, "qemu", self.tree, lambda t, a: DEV)

    def test_a_release_configuration_is_refused(self):
        self.image("standard")
        why = self.refused(self.t.dev_image, "standard", self.tree, lambda t, a: RELEASE)
        self.assertIn("release configuration", why)

    def test_a_configuration_without_path_only_attestation_is_refused(self):
        cfg = dict(DEV, features=["nonos-dev-twin"])
        self.image("qemu-dev")
        self.refused(self.t.dev_image, "qemu", self.tree, lambda t, a: cfg)

    def test_an_image_not_built_is_refused(self):
        why = self.refused(self.t.dev_image, "qemu", self.tree, lambda t, a: DEV)
        self.assertIn("no development image", why)

    def test_the_development_twin_with_its_image_is_admitted(self):
        img = self.image("qemu-dev")
        asked = []
        got = self.t.dev_image("qemu", self.tree, lambda t, a: asked.append(a) or DEV)
        self.assertEqual((got, asked), (img, ["qemu-dev"]))

    def test_a_key_other_than_the_pinned_one_is_refused(self):
        key(self.tree / ".keys/device_policy_p256.pem")
        pin(self.tree, key(Path(self.dir.name) / "other.pem"))
        why = self.refused(self.t.scratch_public, self.tree, self.root)
        self.assertIn("not the key the development build pinned", why)

    def test_the_checkouts_own_key_is_refused(self):
        public = key(self.tree / ".keys/device_policy_p256.pem")
        pin(self.tree, public)
        pin(self.root, public)
        why = self.refused(self.t.scratch_public, self.tree, self.root)
        self.assertIn("checkout's own", why)

    def test_a_copy_without_a_scratch_key_is_refused(self):
        self.refused(self.t.scratch_public, self.tree, self.root)

    def test_the_pinned_scratch_key_is_admitted(self):
        public = key(self.tree / ".keys/device_policy_p256.pem")
        pin(self.tree, public)
        pin(self.root, key(Path(self.dir.name) / "release.pem"))
        self.assertEqual(self.t.scratch_public(self.tree, self.root), public)


if __name__ == "__main__":
    unittest.main()
