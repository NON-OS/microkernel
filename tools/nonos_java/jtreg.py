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
"""The files of the pinned source that the jtreg cases of java-test
(userland/nonos_java/suite) are compiled from and read, taken from the
tarball into a tree of their own, so the whole source need not be
unpacked:

    python3 -m nonos_java.jtreg OUT [--list LIST] [--cache DIR]

OUT/test/jdk/DIR/* for the directory DIR of each test the list (test/jdk
relative, `run PATH CLASS [ARG...]`, test/jtreg-tier1.txt by default)
runs: its .java files, which javac reads as the source path of that test,
and its other files, which jtreg puts on the class path of the test
(Bug4083270Test.properties); and OUT/cases.txt, the run lines alone. DATA
are the files of the tree a test reads by a path relative to its own
directory (test.src), taken too: LSRDataTest reads the language subtag
registry of src/java.base."""

import argparse
import os
import sys
import tarfile

from nonos_rust_musl.tree import fetch

from . import pins

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
LIST = os.path.join(ROOT, "userland", "nonos_java", "test", "jtreg-tier1.txt")
DATA = ("src/java.base/share/data/lsrdata/language-subtag-registry.txt",)


def runs(text):
    """The run lines of a list, each `run PATH CLASS [ARG...]` with a path
    of a .java file under test/jdk that stays inside it."""
    out = []
    for line in text.splitlines():
        words = line.split()
        if not words or words[0] != "run":
            continue
        path = words[1] if len(words) > 2 else ""
        parts = path.split("/")
        if not path.endswith(".java") or path.startswith("/") or any(p in ("", ".", "..") for p in parts):
            raise SystemExit(f"nonos_java.jtreg: not a run line of a test under test/jdk: {line}")
        out.append(" ".join(words))
    return out


def wanted(lines):
    """What the runs need: the directories under test/jdk whose files are
    taken (those directly in each, not those of a directory under it), and
    the paths of DATA under the release directory."""
    dirs = {os.path.dirname(line.split()[1]) for line in lines}
    return dirs, set(DATA)


def take(tarball, name, lines, out):
    """Write the files `wanted` names from `tarball` under OUT; the count."""
    dirs, data = wanted(lines)
    root = f"{name}/"
    count = 0
    with tarfile.open(tarball) as t:
        for m in t:
            if not (m.isfile() and m.name.startswith(root)):
                continue
            rel = m.name[len(root):]
            test = rel[len("test/jdk/"):] if rel.startswith("test/jdk/") else None
            if not (rel in data or (test and os.path.dirname(test) in dirs)):
                continue
            dest = os.path.join(out, rel)
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with t.extractfile(m) as src, open(dest, "wb") as f:
                f.write(src.read())
            count += 1
    missing = [d for d in data if not os.path.isfile(os.path.join(out, d))]
    missing += [line.split()[1] for line in lines
                if not os.path.isfile(os.path.join(out, "test/jdk", line.split()[1]))]
    if missing:
        raise SystemExit(f"nonos_java.jtreg: not in {tarball}: {', '.join(sorted(set(missing)))}")
    return count


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_java.jtreg", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--list", default=LIST)
    ap.add_argument("--cache", default=os.environ.get("NONOS_SRC_CACHE", "target/src-cache"))
    a = ap.parse_args(argv)
    with open(a.list, encoding="utf-8") as f:
        lines = runs(f.read())
    os.makedirs(a.cache, exist_ok=True)
    tarball = fetch(a.cache, pins.SRC_TARBALL, pins.SRC_URL, pins.SRC_SHA256)
    count = take(tarball, pins.SRC_NAME, lines, a.out)
    with open(os.path.join(a.out, "cases.txt"), "w", encoding="utf-8") as f:
        f.write("".join(line + "\n" for line in lines))
    print(f"nonos_java.jtreg: {len(lines)} runs, {count} files to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
