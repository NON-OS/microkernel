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

"""A development image stopped at its pack: nonos-store-pack found no file
in the capsules the seal had built minutes before. The host keeps disk free,
and when free space fell under its floor nix collected every store path no
root held, and the builds of the image ran with --no-link. These tests hold
each nix build of the image and its seal to a root that lives until the
image is written."""

import ast
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import run  # noqa: E402

SOURCES = [ROOT / "tools/nonos-dev-image",
           *sorted((ROOT / "tools/nonos_dev_image").glob("*.py")),
           *sorted((ROOT / "tools/nonos_seal").glob("*.py"))]


def builds(path):
    """The constant arguments of each call that runs `nix build`, by line."""
    for node in ast.walk(ast.parse(path.read_text())):
        if isinstance(node, ast.Call):
            words = [a.value for a in node.args if isinstance(a, ast.Constant)]
            if words[:2] == ["nix", "build"]:
                yield node.lineno, words


class GcRoots(unittest.TestCase):
    def test_every_nix_build_is_rooted(self):
        found, bare = 0, []
        for path in SOURCES:
            for line, words in builds(path):
                found += 1
                if "--out-link" not in words or "--no-link" in words:
                    bare.append(f"{path.relative_to(ROOT)}:{line}")
        self.assertEqual(bare, [])
        # host-tools, the kernel, cpython and the one builder of the seal.
        self.assertGreaterEqual(found, 4)

    def test_no_source_names_no_link(self):
        held = [str(p.relative_to(ROOT)) for p in SOURCES if "--no-link" in p.read_text()]
        self.assertEqual(held, [])

    def test_the_seal_roots_each_build_apart_beside_its_logs(self):
        step = mock.Mock(logdir="/out/dev/logs", count=6)
        run.nix_build(step, "dev.devCapsules")
        step.count = 9
        run.nix_build(step, "dev.devCapsules")
        links = [c.args[c.args.index("--out-link") + 1] for c in step.run.call_args_list]
        self.assertEqual(links, ["/out/dev/gcroots/007-dev.devCapsules",
                                 "/out/dev/gcroots/010-dev.devCapsules"])

    def test_the_seal_drops_its_roots_once_the_image_is_written(self):
        text = (ROOT / "tools/nonos_seal/__main__.py").read_text()
        self.assertLess(text.index("sums.write(out, img, iso)"),
                        text.index('shutil.rmtree(os.path.join(out, "gcroots")'))


if __name__ == "__main__":
    unittest.main()
