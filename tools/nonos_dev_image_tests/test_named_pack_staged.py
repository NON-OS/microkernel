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

"""A development kernel with go-test stopped at named_go.rs: it compiles in
target/upstream-go-test/pack/{compile,asm,link}.elf, which only
build-tools.sh writes, and the Nix kernel build staged the program of
go-test alone, never its pack. These tests hold every file the kernel
compiles in from target/upstream-<slug>/, other than a capsule program, to
a copy the kernel build makes from the upstream build that installs it."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
IMAGE = (ROOT / "tools/nix/image.nix").read_text()
INCLUDE = re.compile(r'include_bytes!\("(?:\.\./)+target/upstream-([\w-]+)/(\w+)/([\w.-]+)"\)')
# A kernel build copies a directory of an upstream build into the tree,
# under the feature of its capsule.
STAGE = re.compile(r'builtins\.elem "([\w-]+)" cfg\.enabled\) "mkdir -p target/upstream-([\w-]+) && '
                   r'cp -r \$\{capsules\.upstream\.([\w-]+)\}/(\w+) target/upstream-([\w-]+)/(\w+)"')


def included():
    """(slug, directory, file, source) of each file the kernel compiles in
    from an upstream build that is not the program of a capsule."""
    for path in sorted((ROOT / "src").rglob("*.rs")):
        for slug, folder, name in INCLUDE.findall(path.read_text(errors="replace")):
            if folder != "bin":
                yield slug, folder, name, path


def staged():
    """slug -> (feature, directory) of each upstream directory the kernel
    build stages, the copy held to one slug and one directory."""
    out = {}
    for feature, made, slug, folder, into, folder_into in STAGE.findall(IMAGE):
        if made == slug == into and folder == folder_into:
            out[slug] = (feature, folder)
    return out


class NamedPack(unittest.TestCase):
    def test_the_go_test_pack_is_compiled_in(self):
        names = {(s, d, n) for s, d, n, _ in included()}
        for tool in ("compile", "asm", "link"):
            self.assertIn(("go-test", "pack", f"{tool}.elf"), names)

    def test_every_compiled_in_upstream_file_is_staged_by_the_kernel_build(self):
        stage = staged()
        for slug, folder, name, path in included():
            where = f"{path.relative_to(ROOT)}: target/upstream-{slug}/{folder}/{name}"
            self.assertIn(slug, stage, where)
            feature, copied = stage[slug]
            self.assertEqual(copied, folder, where)
            self.assertEqual(feature, f"nonos-capsule-{slug}", where)

    def test_the_upstream_build_installs_each_staged_file(self):
        nix = (ROOT / "tools/nix/go-test.nix").read_text()
        for slug, folder, name, _ in included():
            if slug == "go-test":
                tool = name.removesuffix(".elf")
                self.assertIn(tool, re.search(r"for t in ([\w ]+); do", nix).group(1).split())
                self.assertIn(f"$out/{folder}/$t.elf", nix)

    def test_the_stage_runs_before_the_object_branch(self):
        # The object of a blobs kernel compiles named_go.rs too, and skips
        # what is placed for the capsule pieces alone.
        script = IMAGE[IMAGE.index("kernelFor ="):]
        self.assertLess(script.index("cp -r ${capsules.upstream.go-test}/pack"),
                        script.index("${lib.optionalString (!object) ''"))


if __name__ == "__main__":
    unittest.main()
