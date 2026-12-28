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
"""A recipe source (src.recipe, tools/nix/src.nix) leaves out the walks of
booted rows inside its folders, so an edit to a walk rebuilds no runtime. It
may leave out only a walk nothing reads: no file kept in that source and no
line of the recipe names it or globs for walks, every walk a Rust
include_str!/include_bytes! names stays in the source of the crate that reads
it (setup_layout_proofs reads walks of the cpython and musl folders), and the
sources of crates leave out no walk.

    python3 tools/nix/test_recipe_sources.py"""

import json
import re
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NIX = ROOT / "tools/nix"
# A line that only says something: a comment of shell, Python, Nix, C or Rust.
COMMENT = re.compile(r"^\s*(#|//|/\*|\*|--)")
# How a file reads walks without naming one: a glob or a test of the suffix.
GLOB = re.compile(r"""\*\.steps|["']\.steps["']|"steps"\)|suffix\s*==\s*["']\.steps""")


def tracked(pattern="*"):
    out = subprocess.run(["git", "ls-files", "-z", "--", pattern], cwd=ROOT, capture_output=True, check=True)
    return [p for p in out.stdout.decode().split("\0") if p]


def lists(text):
    """NAME = [ "a" "b" ]; of a Nix file, by name."""
    return {m.group(1): re.findall(r'"([^"$]+)"', m.group(2))
            for m in re.finditer(r'\b([A-Za-z_][\w-]*)\s*=\s*\[([^\]]*)\]\s*;', text)}


def recipes():
    """(nix file, line, paths) of each src.recipe call, its paths resolved
    through the lists of its own file."""
    out = []
    for nix in sorted(NIX.glob("*.nix")):
        text = nix.read_text()
        named = lists(text)
        for m in re.finditer(r"src\.recipe\s+(\(?[^;\n]*)", text):
            call = m.group(1)
            paths = re.findall(r'"([^"$]+)"', call)
            for name in re.findall(r"(?<![\w\"-])([A-Za-z_][\w]*)(?![\w\"-])", call.replace("++", " ")):
                paths += named.get(name, [])
            out.append((nix, text[:m.start()].count("\n") + 1, paths))
    return out


def split(paths, files):
    """(kept, left out) of the tracked `files` under `paths`."""
    kept, out = set(), set()
    for p in paths:
        for f in files:
            if f == p:
                kept.add(f)
            elif f.startswith(p.rstrip("/") + "/"):
                (out if f.endswith(".steps") else kept).add(f)
    return kept, out


def read_as(name):
    """How a line reads the file `name`: inside a quoted string, or as a path
    a shell line passes on. A sentence that mentions it reads nothing."""
    n = re.escape(name)
    return re.compile(rf"""(["'])[^"'\n]*{n}[^"'\n]*\1|[$/][\w${{}}./-]*{n}""")


def said(path):
    """The lines of `path` that are not comments, or none for a file not text
    or one people read (markdown, which no build reads)."""
    if path.endswith(".md"):
        return []
    try:
        return [l for l in (ROOT / path).read_text().splitlines() if not COMMENT.match(l)]
    except (UnicodeDecodeError, OSError):
        return []


class RecipeSources(unittest.TestCase):
    def setUp(self):
        self.files = tracked()

    def test_the_runtimes_of_the_test_image_are_recipes(self):
        whole = {p for _, _, paths in recipes() for p in paths}
        for folder in ("userland/nonos_musl", "userland/nonos_libcxx", "userland/nonos_r", "userland/nonos_java",
                       "userland/nonos_haskell", "userland/nonos_erlang", "userland/nonos_cpython"):
            self.assertIn(folder, whole, folder)

    def test_a_recipe_leaves_out_only_walks_nothing_in_it_reads(self):
        for nix, line, paths in recipes():
            kept, out = split(paths, self.files)
            names = [read_as(n) for n in sorted({Path(w).name for w in out})]
            for path in sorted(kept) + [str(nix.relative_to(ROOT))]:
                lines = said(path)
                with self.subTest(recipe=f"{nix.name}:{line}", file=path):
                    self.assertEqual([l for l in lines if GLOB.search(l)], [], "it reads walks by a glob")
                    self.assertEqual([l for l in lines if any(n.search(l) for n in names)], [], "it reads a walk left out")

    def test_a_walk_rust_includes_stays_in_the_source_of_its_crate(self):
        inputs = json.loads((NIX / "inputs.json").read_text())
        include = re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+\.steps)"')
        found = 0
        for rs in tracked("*.rs"):
            for rel in include.findall((ROOT / rs).read_text(errors="replace")):
                walk = (ROOT / rs).parent.joinpath(rel).resolve().relative_to(ROOT).as_posix()
                crate = next((c for c in inputs if c != "." and rs.startswith(c.rstrip("/") + "/")), None)
                if crate is None:
                    continue
                found += 1
                with self.subTest(rs=rs, walk=walk):
                    self.assertTrue(any(walk == p or walk.startswith(p.rstrip("/") + "/")
                                        for p in inputs[crate]["include"] + inputs[crate].get("extra", [])), crate)
        self.assertGreater(found, 0, "the crates that read walks are found")

    def test_the_sources_of_crates_leave_out_no_walk(self):
        text = (NIX / "src.nix").read_text()
        crate = text[text.index("crateWithout =\n"):text.index("crate = dir")]
        self.assertNotIn("walks", crate)
        self.assertNotIn("steps", crate)


if __name__ == "__main__":
    unittest.main()
