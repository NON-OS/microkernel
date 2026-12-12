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
"""The files java-test places before it starts the VM, as one pack in the
format of tools/nonos_ruby/pack.py, which runner.c of
userland/nonos_java/suite writes out under its directory, or laid out in a
directory for the Linux reference run (suite/host.sh):

    python3 -m nonos_java.pack OUT --jdk IMAGE --suite SUITE [--kotlin DIR] [--lay]

jdk/ is the runtime image IMAGE that jlink made, but its bin/: the program
is the capsule itself, and runner.c writes the file the VM finds its home
by. SUITE is what suite/classes.sh wrote: java-test.jar, hello.jar,
hello.expected and jtreg/. DIR is OUT/image of userland/nonos_kotlin/build.sh,
whose kotlin-stdlib.jar and kotlin-test.jar are taken when given. A link of
the image is taken as the file it names, which must be inside the image."""

import argparse
import os
import sys

from nonos_ruby.carry import Refused
from nonos_ruby.pack import lay, pack

SUITE = ("java-test.jar", "hello.jar", "hello.expected")
KOTLIN = ("kotlin-stdlib.jar", "kotlin-test.jar")


def tree(top, prefix, skip=()):
    """(PREFIX/NAME, path) for each file under `top` but the directories
    of `skip`, sorted, each link resolved inside `top`."""
    top = os.path.realpath(top)
    out = []
    for here, dirs, files in os.walk(top):
        rel = os.path.relpath(here, top)
        dirs[:] = sorted(d for d in dirs if os.path.normpath(os.path.join(rel, d)) not in skip)
        for f in files:
            path = os.path.join(here, f)
            real = os.path.realpath(path)
            if not real.startswith(top + os.sep) or not os.path.isfile(real):
                raise Refused(f"{path} is not a file inside {top}")
            out.append((os.path.normpath(os.path.join(prefix, rel, f)), real))
    return sorted(out)


def carried(jdk, suite, kotlin=None):
    """Every (name, path) the pack holds."""
    if not os.path.isfile(os.path.join(jdk, "lib", "modules")):
        raise Refused(f"{jdk} is no runtime image: no lib/modules")
    files = tree(jdk, "jdk", skip=("bin",))
    for name in SUITE:
        files.append((name, os.path.join(suite, name)))
    files += tree(os.path.join(suite, "jtreg"), "jtreg")
    for name in KOTLIN if kotlin else ():
        files.append((name, os.path.join(kotlin, name)))
    missing = [path for _, path in files if not os.path.isfile(path)]
    if missing:
        raise Refused(f"missing: {', '.join(missing)}")
    return files


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_java.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--jdk", required=True, help="the runtime image jlink made")
    ap.add_argument("--suite", required=True, help="what suite/classes.sh wrote")
    ap.add_argument("--kotlin", help="OUT/image of userland/nonos_kotlin/build.sh")
    ap.add_argument("--lay", action="store_true", help="lay the files out in OUT, no pack")
    a = ap.parse_args(argv)
    try:
        files = carried(a.jdk, a.suite, a.kotlin)
        if a.lay:
            lay(files, a.out)
        else:
            with open(a.out, "wb") as f:
                f.write(pack(files))
    except (Refused, OSError) as e:
        print(f"nonos_java.pack: {e}", file=sys.stderr)
        return 1
    size = sum(os.path.getsize(path) for _, path in files)
    print(f"nonos_java.pack: {len(files)} files, {size} bytes, to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
