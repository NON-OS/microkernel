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
"""The kernel bakes the records of the NONOS-TOOLS packs from the very output
the seal packs them from: the capsule of each pack, which devCapsules links
and the seal keeps rooted (tools/nix/image.nix, regionSources). Read from the
upstream build instead, the records came from a path nothing rooted once the
capsule had copied it; a host that collected it mid-build built it again for
the kernel, and an R build that differs from the first gave records the
seal's pack could not match.

The evaluation runs only where nix is: it imports image.nix with each capsule
and each upstream output named apart, and asks which the records read."""

import json
import shutil
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
IMAGE = ROOT / "tools/nix/image.nix"
STORE = ROOT / "tools/nix/store.json"


def packs():
    """The slug and file of each NONOS-TOOLS entry in the store groups."""
    out = []
    for group, entries in json.loads(STORE.read_text()).items():
        for e in entries:
            if e["path"].startswith("/toolchains/"):
                slug, rest = e["file"].removeprefix("target/upstream-").split("/", 1)
                out.append((group, slug, rest))
    return out


def evaluate(enabled):
    lock = json.loads((ROOT / "flake.lock").read_text())["nodes"]["nixpkgs"]["locked"]
    slugs = sorted({s for _, s, _ in packs()})
    named = lambda where: "{ " + " ".join(f'"{s}" = "/{where}/{s}";' for s in slugs) + " }"
    expr = f"""
      let
        nixpkgs = builtins.fetchTree {{ type = "github"; owner = "{lock['owner']}"; repo = "{lock['repo']}";
          rev = "{lock['rev']}"; narHash = "{lock['narHash']}"; }};
        lib = import (nixpkgs + "/lib");
        no = what: throw "the region sources read ${{what}}";
        image = import {IMAGE} {{
          inherit lib;
          pkgs = no "pkgs"; pins = no "pins"; rustBuild = no "rustBuild"; src = no "src"; self = no "self";
          capsules = {{ upstream = {named("upstream")}; bySlugDev = {named("capsule")}; bySlug = no "the release set"; }};
        }};
      in image.regionSources {{ name = "t"; release = false; store = {{ }}; enabled = [ {" ".join(json.dumps(f) for f in enabled)} ]; }}
    """
    run = subprocess.run(["nix", "eval", "--impure", "--json", "--expr", expr],
                         capture_output=True, text=True, timeout=600)
    if run.returncode != 0:
        raise AssertionError(run.stderr)
    return json.loads(run.stdout)


class RecordsReadTheSealedOutput(unittest.TestCase):
    def test_every_pack_comes_from_an_upstream_build(self):
        self.assertTrue(packs(), "store.json names no NONOS-TOOLS pack")
        self.assertEqual(sorted(g for g, _, _ in packs()), ["java_test", "r_test"])

    def test_image_nix_reads_no_upstream_output_for_the_records(self):
        text = IMAGE.read_text()
        start = text.index("regionBundle = ")
        body = text[start:text.index("regionRecords = ", start)]
        self.assertNotIn("capsules.upstream", body)
        self.assertIn("(capsuleSet cfg)", body)

    @unittest.skipUnless(shutil.which("nix"), "needs nix to evaluate image.nix")
    def test_the_records_read_the_capsule_the_seal_packs(self):
        got = evaluate(["nonos-capsule-java-test", "nonos-capsule-r-test"])
        want = [{"name": slug, "file": rest.rsplit("/", 1)[-1], "from": f"/capsule/{slug}/{rest}"}
                for _, slug, rest in packs()]
        key = lambda b: b["name"]
        self.assertEqual(sorted(got, key=key), sorted(want, key=key))

    @unittest.skipUnless(shutil.which("nix"), "needs nix to evaluate image.nix")
    def test_an_image_without_the_features_reads_none(self):
        self.assertEqual(evaluate([]), [])


if __name__ == "__main__":
    unittest.main()
