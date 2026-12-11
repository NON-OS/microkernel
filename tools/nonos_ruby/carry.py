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
"""The files ruby-test carries (userland/nonos_ruby/suite): which ones, from
the pinned CRuby tree, the library `make install` lays out and the suite
directory. The case list (suite/cases.txt) names the bootstrap and
test/ruby files; a name it gives that the tree does not have refuses the
whole set."""

import os

# The parts of the library left out: RubyGems and Bundler, which the runner
# turns off (--disable-gems). Of the rest only the Ruby files are carried:
# the extension libraries are linked into the program.
LEFT_OUT = ("rubygems", "rubygems.rb", "bundler", "bundler.rb", "bundled_gems.rb")
SUITE_FILES = (".rb", ".txt")


class Refused(Exception):
    pass


def listed(cases_txt):
    """The bootstrap files and the test/ruby files cases.txt names."""
    out = {"btest": [], "unit": []}
    with open(cases_txt, encoding="utf-8") as f:
        for line in f:
            words = line.split()
            if not words or words[0].startswith("#"):
                continue
            if words[0] not in out or len(words) < 2:
                raise Refused(f"{cases_txt}: a line it does not know: {line.strip()}")
            for name in words[1:]:
                if "/" in name or not name.startswith("test_") or not name.endswith(".rb"):
                    raise Refused(f"{cases_txt}: not a test file name: {name}")
                out[words[0]].append(name)
    if not out["btest"] and not out["unit"]:
        raise Refused(f"{cases_txt}: names no case")
    return out


def walk(top, prefix, skip=()):
    """(name, path) for every file under `top`, named under `prefix`."""
    out = []
    for d, dirs, files in os.walk(top):
        rel = os.path.relpath(d, top)
        dirs[:] = sorted(x for x in dirs if not (rel == "." and x in skip))
        for f in sorted(files):
            if rel == "." and f in skip:
                continue
            name = f if rel == "." else os.path.join(rel, f)
            out.append((f"{prefix}/{name}", os.path.join(d, f)))
    return out


def carried(src, suite, lib=None):
    """Every (name, path) ruby-test carries, sorted by name. `lib` is the
    library directory (usr/lib/ruby/4.0.0 under the install); the Linux
    reference leaves it out and runs on the library of its own ruby."""
    names = listed(os.path.join(suite, "cases.txt"))
    out = [(f"suite/{f}", os.path.join(suite, f)) for f in sorted(os.listdir(suite))
           if f.endswith(SUITE_FILES)]
    for f in names["btest"]:
        out.append((f"bootstraptest/{f}", os.path.join(src, "bootstraptest", f)))
    units = set(names["unit"])
    for name, path in walk(os.path.join(src, "test/ruby"), "test/ruby"):
        base = name[len("test/ruby/"):]
        if base.startswith("test_") and "/" not in base and base not in units:
            continue
        units.discard(base)
        out.append((name, path))
    if units:
        raise Refused(f"the tree has no test/ruby/{', '.join(sorted(units))}")
    out += walk(os.path.join(src, "test/lib"), "test/lib")
    out += walk(os.path.join(src, "tool/lib"), "tool/lib")
    if lib is not None:
        out += [(n, p) for n, p in walk(lib, "lib", LEFT_OUT) if n.endswith(".rb")]
    missing = [p for _, p in out if not os.path.isfile(p)]
    if missing:
        raise Refused(f"not in the tree: {missing[0]}")
    return sorted(out)
