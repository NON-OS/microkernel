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
"""The copyleft source set: its plan from the tree, and the directory it
writes held complete. Nothing here downloads: a fake tree and a filled cache
stand in for the network, and each mutant breaks one thing the check must
name."""

import hashlib
import io
import json
import os
import shutil
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

from nonos_sbom import copyleft_sources as cs

NIX = """{ pkgs }:
let
  terminalPins = [ "ncurses" "readline" ] ++ map (n: "readline83-00${toString n}") [ 1 2 ];
  recipes = {
    tool.pins = [ "tool" ];
    shell = {
      pins = [ "shell" "zlib" ] ++ terminalPins;
      files = [ "tools/linux-userland/lib/terminal.sh" "data/extra.txt" ];
    };
    plain.pins = [ "plain" ];
    rg = crate "rg" "ripgrep" ./locks/rg.lock;
  };
in recipes
"""
TERMINAL = """# ncurses_build and readline_build: the terminal libraries.
ncurses_build() {
\ttar -xzf "$(fetch ncurses)" -C "$work"
}
readline_build() {
\ttar -xzf "$(fetch readline)" -C "$work"
\tfor n in 001 002; do patch <"$(fetch "readline83-$n")"; done
}
"""
FILES = {
    "tools/linux-userland/tool.sh": 'tar -xzf "$(fetch tool)" -C "$work"\n',
    "tools/linux-userland/shell.sh": ('tar -xzf "$(fetch shell)" -C "$work"\nz=$(fetch zlib)\n'
                                      '. "$root/tools/linux-userland/lib/terminal.sh"\nncurses_build x y\nreadline_build x y\n'),
    "tools/linux-userland/plain.sh": 'tar -xzf "$(fetch plain)" -C "$work"\n',
    "tools/linux-userland/lib/terminal.sh": TERMINAL,
    "tools/linux-userland/licences.txt": "# recipe output pin members\ntool tool tool COPYING\nshell sh shell COPYING\n",
    "tools/nix/userland.nix": NIX,
    "tools/nonos-linux-userland-build": "#!/bin/sh\n",
    "tools/nonos-zig": "#!/bin/sh\n",
    "userland/linux_userland/Userland.mk": "# install\n",
    "data/extra.txt": "input\n",
}
PINS = ["tool", "shell", "zlib", "ncurses", "readline", "readline83-001", "readline83-002", "plain"]


def body(name):
    return ("bytes of " + name + "\n").encode()


def beside(**extra):
    parts = [
        {"name": "tool", "licence": "GPL-2.0-or-later", "kind": "program", "ships": "/linux/usr/bin/tool",
         "source": "/linux/usr/share/licenses/tool/SOURCE"},
        {"name": "readline", "licence": "GPL-3.0-or-later", "kind": "program", "ships": "/linux/usr/bin/sh",
         "source": "/linux/usr/share/licenses/readline/SOURCE"},
        {"name": "plain", "licence": "MIT", "kind": "program", "ships": "/linux/usr/bin/plain"},
        {"name": "builder", "licence": "LGPL-2.1-or-later", "kind": "build tool"},
        {"name": "gone", "licence": "FTL OR GPL-2.0-or-later", "kind": "not in the image"},
    ]
    parts += extra.get("more", [])
    return {"about": "test", "parts": parts}


class Tree:
    def __init__(self):
        self.root = tempfile.mkdtemp()
        self.cache = os.path.join(self.root, "cache")
        os.makedirs(self.cache)
        for rel, text in FILES.items():
            self.write(rel, text)
        self.write(cs.BESIDE, json.dumps(beside()))
        lines = []
        for name in PINS:
            url = "https://example.invalid/src/%s-1.0.tar.gz" % name
            with open(os.path.join(self.cache, os.path.basename(url)), "wb") as f:
                f.write(body(name))
            lines.append("%s %s %s MIT" % (name, url, hashlib.sha256(body(name)).hexdigest()))
        self.write(cs.SOURCES, "# pins\n" + "\n".join(lines) + "\n")

    def write(self, rel, text):
        path = os.path.join(self.root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)

    def edit(self, rel, old, new):
        text = cs.read(rel, self.root)
        assert old in text, (rel, old)
        self.write(rel, text.replace(old, new, 1))


class Parse(unittest.TestCase):
    def test_copyleft_names_any_gpl(self):
        self.assertTrue(cs.copyleft("Artistic-1.0-Perl OR GPL-1.0-or-later"))
        self.assertTrue(cs.copyleft("0BSD AND LGPL-2.1-or-later"))
        self.assertTrue(cs.copyleft("AGPL-3.0-or-later"))
        self.assertFalse(cs.copyleft("PSF-2.0 AND 0BSD"))
        self.assertFalse(cs.copyleft("MIT"))

    def test_recipes_read_lists_lets_and_maps(self):
        r = cs.recipes(NIX)
        self.assertEqual(r["tool"]["pins"], ["tool"])
        self.assertEqual(r["shell"]["pins"], ["shell", "zlib", "ncurses", "readline", "readline83-001", "readline83-002"])
        self.assertEqual(r["shell"]["files"], ["tools/linux-userland/lib/terminal.sh", "data/extra.txt"])
        self.assertEqual(r["rg"]["pins"], [])

    def test_unreadable_pins_are_refused(self):
        with self.assertRaises(cs.PlanError):
            cs.recipes(NIX.replace('tool.pins = [ "tool" ];', "tool.pins = somethingElse;"))

    def test_library_fetches_count_only_when_called(self):
        t = Tree()
        self.addCleanup(shutil.rmtree, t.root)
        t.edit("tools/linux-userland/shell.sh", "readline_build x y\n", "")
        seen, libs = cs.fetched("shell", t.root)
        self.assertEqual(seen, {"shell", "zlib", "ncurses"})
        self.assertEqual(libs, ["tools/linux-userland/lib/terminal.sh"])


class PlanOfTree(unittest.TestCase):
    def test_the_tree_plans(self):
        p = cs.plan()
        names = {part["name"] for part in p["parts"]}
        self.assertIn("readline", names)
        self.assertIn("make", names)
        self.assertIn("readline83-006", p["recipes"]["python"])
        self.assertIn("tools/linux-userland/lib/terminal.sh", p["build"])
        for part in p["parts"]:
            self.assertTrue(part["recipes"], part["name"])


class Fake(unittest.TestCase):
    def setUp(self):
        self.t = Tree()
        self.addCleanup(shutil.rmtree, self.t.root)
        self.out = os.path.join(self.t.root, "out")

    def plan_fails(self, needle):
        with self.assertRaises(cs.PlanError) as e:
            cs.plan(self.t.root)
        self.assertIn(needle, str(e.exception))


class Gathered(Fake):
    def test_plan_takes_copyleft_parts_and_whole_recipes(self):
        p = cs.plan(self.t.root)
        self.assertEqual([x["name"] for x in p["parts"]], ["tool", "readline"])
        self.assertEqual(sorted(p["recipes"]), ["shell", "tool"])
        self.assertEqual([s["name"] for s in p["sources"]],
                         ["shell", "zlib", "ncurses", "readline", "readline83-001", "readline83-002", "tool"])
        self.assertIn("data/extra.txt", p["build"])
        self.assertNotIn("tools/linux-userland/plain.sh", p["build"])

    def test_gather_then_verify(self):
        cs.gather(self.out, self.t.cache, self.t.root)
        self.assertEqual(cs.verify(self.out, self.t.root), [])
        sums = cs.read("SHA256SUMS", self.out)
        self.assertIn("  sources/readline83-002-1.0.tar.gz\n", sums)
        self.assertIn("  build/tools/linux-userland/lib/terminal.sh\n", sums)
        self.assertIn("  manifest.json\n", sums)

    def test_gather_refuses_a_full_directory(self):
        os.makedirs(self.out)
        open(os.path.join(self.out, "x"), "w").close()
        with self.assertRaises(cs.PlanError):
            cs.gather(self.out, self.t.cache, self.t.root)

    def test_gather_refuses_a_cached_file_of_other_bytes(self):
        with open(os.path.join(self.t.cache, "zlib-1.0.tar.gz"), "wb") as f:
            f.write(b"other")
        with self.assertRaises(cs.PlanError) as e:
            cs.gather(self.out, self.t.cache, self.t.root)
        self.assertIn("not the pinned", str(e.exception))

    def test_main_plan_and_verify(self):
        cs.gather(self.out, self.t.cache, self.t.root)
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
            self.assertEqual(cs.main(["--plan"], self.t.root), 0)
            self.assertEqual(cs.main(["--verify", self.out], self.t.root), 0)
            os.remove(os.path.join(self.out, "sources", "tool-1.0.tar.gz"))
            self.assertEqual(cs.main(["--verify", self.out], self.t.root), 1)


class PlanMutants(Fake):
    def test_a_program_no_recipe_builds(self):
        self.t.write(cs.BESIDE, json.dumps(beside(more=[
            {"name": "orphan", "licence": "GPL-3.0-only", "kind": "program", "ships": "/linux/usr/bin/orphan"}])))
        self.plan_fails("no recipe builds /linux/usr/bin/orphan")

    def test_a_part_with_no_program(self):
        self.t.write(cs.BESIDE, json.dumps(beside(more=[
            {"name": "nowhere", "licence": "GPL-3.0-only", "kind": "data"}])))
        self.plan_fails("names no program")

    def test_a_recipe_that_does_not_pin_the_part(self):
        self.t.edit("tools/nix/userland.nix", '++ terminalPins', '++ [ "ncurses" "readline83-001" "readline83-002" ]')
        self.t.edit("tools/linux-userland/lib/terminal.sh", '"$(fetch readline)"', '"$work/r.tar.gz"')
        self.plan_fails("recipe shell does not pin readline")

    def test_a_fetch_the_pins_do_not_name(self):
        self.t.edit("tools/linux-userland/tool.sh", "\n", '\nx=$(fetch secret)\n')
        self.plan_fails("recipe tool: fetches secret")

    def test_a_pin_sources_lacks(self):
        self.t.edit(cs.SOURCES, "zlib ", "zlibx ")
        self.plan_fails("pin zlib: not in")

    def test_a_build_file_gone(self):
        os.remove(os.path.join(self.t.root, "data/extra.txt"))
        self.plan_fails("build file data/extra.txt")

    def test_a_recipe_script_gone(self):
        os.remove(os.path.join(self.t.root, "tools/linux-userland/tool.sh"))
        self.plan_fails("recipe tool: no tools/linux-userland/tool.sh")


class OutputMutants(Fake):
    def setUp(self):
        super().setUp()
        cs.gather(self.out, self.t.cache, self.t.root)

    def says(self, needle):
        problems = cs.verify(self.out, self.t.root)
        self.assertTrue(any(needle in p for p in problems), problems)

    def test_a_source_missing(self):
        os.remove(os.path.join(self.out, "sources/readline83-001-1.0.tar.gz"))
        self.says("sources/readline83-001-1.0.tar.gz: missing")

    def test_a_source_changed(self):
        with open(os.path.join(self.out, "sources/tool-1.0.tar.gz"), "ab") as f:
            f.write(b"x")
        self.says("sources/tool-1.0.tar.gz: is ")

    def test_a_stray_file(self):
        open(os.path.join(self.out, "sources", "extra.tar.gz"), "w").close()
        self.says("sources/extra.tar.gz: not part of the set")

    def test_sums_that_do_not_hold(self):
        path = os.path.join(self.out, "SHA256SUMS")
        text = cs.read("SHA256SUMS", self.out)
        with open(path, "w") as f:
            f.write(text.replace("  manifest.json\n", "  manifest.json.old\n"))
        self.says("manifest.json: SHA256SUMS does not hold it")

    def test_sums_missing(self):
        os.remove(os.path.join(self.out, "SHA256SUMS"))
        self.says("SHA256SUMS: missing")

    def test_a_build_script_the_tree_changed(self):
        self.t.edit("tools/linux-userland/tool.sh", "tar", "bsdtar")
        self.says("build/tools/linux-userland/tool.sh: is ")

    def test_a_part_added_to_the_tree(self):
        self.t.edit("tools/linux-userland/licences.txt", "shell sh", "plain plain plain COPYING\nshell sh")
        self.t.write(cs.BESIDE, json.dumps(beside(more=[
            {"name": "plain", "licence": "LGPL-2.1-only", "kind": "program", "ships": "/linux/usr/bin/plain"}])))
        self.says("sources/plain-1.0.tar.gz: missing")


if __name__ == "__main__":
    unittest.main()
