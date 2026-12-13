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

"""The development image stopped at its store: nonos-store-pack was handed
target/upstream-cpython/pip.conf, a path no build writes. The seal took a
tool files from the output of its capsule only under lib/, and the capsule
output carried lib/ alone, so pip.conf, at the prefix of CPython, was neither
mapped nor there. These tests hold every file the store names under
target/upstream-<slug>/ to a place in that capsule output that
tools/nix/capsules.nix fills: CPython lib/ and pip.conf, and the wasm spec
the bundle of suite beside wasm."""

import json
import re
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import media  # noqa: E402

STORE = json.loads((ROOT / "tools/nix/store.json").read_text())
CAPSULES = (ROOT / "tools/nix/capsules.nix").read_text()


def upstream_entries():
    for group in STORE.values():
        for entry in group:
            if entry["file"].startswith("target/upstream-"):
                yield entry["file"]


class UpstreamFiles(unittest.TestCase):
    def test_every_upstream_file_maps_into_its_capsule_output(self):
        for src in upstream_entries():
            slug, rest = src[len("target/upstream-"):].split("/", 1)
            self.assertEqual(media.upstream_file("/out", src), f"/out/{slug}/{rest}", src)

    def test_the_capsule_output_carries_what_the_store_names(self):
        # What each capsule copies beside its binary: the cpython capsule from
        # the upstream build, by its first component under the prefix (lib/
        # whole, pip.conf alone); the wasm capsule the spec bundle and the
        # java-test and r-test capsules their packs, by their paths.
        copied = {
            "cpython": set(re.findall(r"cp (?:-r )?\$\{upstream\.cpython\}/([\w.]+)", CAPSULES)),
            "wasm": set(re.findall(r"install -D -m 0644 \$\{wasmSpecBundle\} \$out/([\w./-]+)", CAPSULES)),
            "java-test": set(re.findall(
                r"install -D -m 0644 \$\{upstream\.java-test\}/share/java-test\.pack \$out/([\w./-]+)", CAPSULES)),
            "r-test": set(re.findall(
                r"install -D -m 0644 \$\{upstream\.r-test\}/share/r-test\.pack \$out/([\w./-]+)", CAPSULES)),
        }
        self.assertIn("pip.conf", copied["cpython"])
        self.assertIn("share/wasm-spec/core.bundle", copied["wasm"])
        self.assertIn("share/java-test.pack", copied["java-test"])
        self.assertIn("share/r-test.pack", copied["r-test"])
        for src in upstream_entries():
            slug, rest = src[len("target/upstream-"):].split("/", 1)
            self.assertIn(slug, copied, src)
            self.assertTrue(rest in copied[slug] or rest.split("/", 1)[0] in copied[slug], src)

if __name__ == "__main__":
    unittest.main()
