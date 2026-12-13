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

"""Every development image stopped in its Nix build. The suite steps of PHP,
OCaml and Erlang ran without NONOS_SRC_CACHE, found the cache of the tree
empty and tried to download, and a Nix build has no network. The Java build
ran image.sh through its #! line, and the sandbox has no /usr/bin/env. These
tests hold each script a Nix recipe runs to both rules."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RECIPES = ("tools/nix/capsules.nix", "tools/nix/java-test.nix",
           "tools/nix/haskell-test.nix", "tools/nix/beam-test.nix", "tools/nix/r-test.nix",
           "tools/nix/swift-embedded-test.nix", "tools/nix/dart-runtime.nix", "tools/nix/wasm.nix")
RUN = re.compile(r"\bbash (userland/\S+\.sh)")
CALLS = re.compile(r'bash "\$ROOT/(userland/[^"]+\.sh)"')
DIRECT = re.compile(r'^\s*"\$\{?HERE\}?/[^"]+\.sh"', re.M)


def steps(recipe):
    """(line, script) for each script the recipe runs, a continued line whole."""
    text = (ROOT / recipe).read_text().replace("\\\n", " ")
    for line in text.splitlines():
        for script in RUN.findall(line):
            yield line, script


def reads_cache(script, seen=()):
    """Whether the script, or one it runs from the tree, reads the cache."""
    text = (ROOT / script).read_text()
    if "NONOS_SRC_CACHE" in text:
        return True
    return any(reads_cache(c, seen + (script,)) for c in CALLS.findall(text) if c not in seen)


def exported(recipe):
    return "export HOME=$TMPDIR NONOS_SRC_CACHE=" in (ROOT / recipe).read_text()


class Offline(unittest.TestCase):
    def test_a_step_that_reads_the_cache_is_given_one(self):
        bare = []
        for recipe in RECIPES:
            if exported(recipe):
                continue
            for line, script in steps(recipe):
                if reads_cache(script) and "NONOS_SRC_CACHE=" not in line:
                    bare.append(f"{recipe}: {script}")
        self.assertEqual(bare, [])

    def test_the_suites_that_stopped_are_held(self):
        held = {s for r in RECIPES for _, s in steps(r) if reads_cache(s)}
        for script in ("userland/nonos_php/suite/build.sh",
                       "userland/nonos_ocaml/suite/build.sh",
                       "userland/nonos_erlang/suite/build.sh",
                       "userland/nonos_haskell/suite/build.sh",
                       "userland/nonos_elixir/suite/build.sh",
                       "userland/nonos_r/build.sh"):
            self.assertIn(script, held)

    def test_no_script_a_recipe_runs_starts_another_by_its_hash_bang(self):
        direct = []
        for recipe in RECIPES:
            for _, script in steps(recipe):
                if DIRECT.search((ROOT / script).read_text()):
                    direct.append(script)
        self.assertEqual(sorted(set(direct)), [])

    def test_java_is_one_of_the_scripts_looked_at(self):
        self.assertIn("userland/nonos_java/build.sh",
                      {s for r in RECIPES for _, s in steps(r)})


if __name__ == "__main__":
    unittest.main()
