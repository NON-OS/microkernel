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
"""The files erlang-test carries, as one pack the runner
(userland/nonos_ruby/suite/unpack.h) writes out under its work directory:
every regular file of a stage directory (userland/nonos_erlang/suite/
stage.sh lays it out), in the order of their names.

    python3 -m nonos_erlang.pack OUT --stage STAGE

The pack is that of ruby-test (tools/nonos_ruby/pack.py). The stage must
hold the boot file, the case list and the runner; a link, or a name the
runner does not write, refuses the stage."""

import argparse
import os
import sys

from nonos_ruby.carry import Refused
from nonos_ruby.pack import pack, safe

NEEDED = ("bin/start_clean.boot", "cases.txt", "inetrc", "suite/erlang_test.beam",
          "lib/kernel/ebin/kernel.app", "lib/stdlib/ebin/stdlib.app")


def staged(stage, needed=NEEDED):
    """(name, path) of every regular file under `stage`, sorted by name;
    refused unless every name of `needed` is among them."""
    files = []
    for d, subs, names in os.walk(stage):
        for n in subs + names:
            if os.path.islink(os.path.join(d, n)):
                raise Refused(f"{os.path.join(d, n)} is a link")
        for n in names:
            path = os.path.join(d, n)
            name = os.path.relpath(path, stage).replace(os.sep, "/")
            if not safe(name):
                raise Refused(f"not a name the runner writes: {name}")
            files.append((name, path))
    files.sort()
    have = {name for name, _ in files}
    for need in needed:
        if need not in have:
            raise Refused(f"the stage has no {need}")
    return files


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_erlang.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--stage", required=True, help="the directory suite/stage.sh laid out")
    a = ap.parse_args(argv)
    try:
        files = staged(a.stage)
        data = pack(files)
        with open(a.out, "wb") as f:
            f.write(data)
    except (Refused, OSError) as e:
        print(f"nonos_erlang.pack: {e}", file=sys.stderr)
        return 1
    print(f"nonos_erlang.pack: {len(files)} files, {len(data)} bytes, to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
