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
"""The patch series applied to the pinned OpenJDK source with no fuzz, the
way build.sh applies it, without unpacking the whole tree: only the files
the series changes are taken from the tarball, whose sha256 is checked
first (tree.py). A release whose file moved under a patch fails here.

    python3 -m nonos_java.apply [--cache DIR]

Prints the count of patches and files applied."""

import argparse
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile

from nonos_rust_musl.tree import fetch

from . import pins, series


def extract(tarball, name, paths, dest):
    """NAME/PATH of `tarball` for each of `paths`, written to DEST/PATH.
    Every path must be a regular file in the tarball."""
    wanted = {f"{name}/{p}": p for p in paths}
    found = set()
    with tarfile.open(tarball) as t:
        for m in t:
            path = wanted.get(m.name)
            if path is None:
                continue
            if not m.isfile():
                raise SystemExit(f"{tarball}: {m.name} is not a file")
            out = os.path.join(dest, path)
            os.makedirs(os.path.dirname(out), exist_ok=True)
            with t.extractfile(m) as src, open(out, "wb") as f:
                shutil.copyfileobj(src, f)
            found.add(path)
    missing = sorted(set(paths) - found)
    if missing:
        raise SystemExit(f"{tarball}: no {', '.join(missing)} under {name}")


def apply(tree, directory):
    """Each patch of `directory` onto `tree`, in order, with no fuzz."""
    done = series.series(directory)
    for name, text in done:
        r = subprocess.run(["patch", "-d", tree, "-p1", "-f", "-F", "0", "-s"], input=text,
                           text=True, capture_output=True, check=False)
        if r.returncode != 0:
            raise SystemExit(f"{name} does not apply with no fuzz:\n{r.stdout}{r.stderr}")
    return len(done)


def check(tarball, name, directory=series.PATCHES):
    """(patches, files): the series applied onto the files of `tarball`."""
    paths = series.changed(directory)
    with tempfile.TemporaryDirectory() as tree:
        extract(tarball, name, paths, tree)
        return apply(tree, directory), len(paths)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_java.apply", description=__doc__.split("\n\n")[0])
    ap.add_argument("--cache", default=os.environ.get("NONOS_SRC_CACHE", "target/src-cache"))
    a = ap.parse_args(argv)
    os.makedirs(a.cache, exist_ok=True)
    tarball = fetch(a.cache, pins.SRC_TARBALL, pins.SRC_URL, pins.SRC_SHA256)
    patches, files = check(tarball, pins.SRC_NAME)
    print(f"nonos_java: {patches} patches apply with no fuzz to {files} files of {pins.SRC_NAME}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
