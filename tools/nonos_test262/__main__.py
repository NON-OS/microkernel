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
"""nonos_test262 compare LINUX_LOG NONOS_LOG [--json]: test262 on NONOS
held against Linux; refused when either log has no Result line, so a run
that never finished is not read as one that passed.
nonos_test262 digest DIR [--part P]...: the tree digest of a checkout (test262
harness and test, or the parts named).
nonos_test262 steps [--qjs]: the tools/nonos-drive steps that run it on a
development image (steps.py), or with --qjs the suite of QuickJS-ng the
runner carries (userland/nonos_js/test262/qjs.steps)."""

import argparse
import json
import sys

from . import compare, parse, steps, tree


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_test262", description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("compare")
    c.add_argument("linux_log")
    c.add_argument("nonos_log")
    c.add_argument("--json", action="store_true")
    d = sub.add_parser("digest")
    d.add_argument("dir")
    d.add_argument("--part", action="append", help="a directory to digest (default harness and test)")
    sub.add_parser("steps").add_argument("--qjs", action="store_true")
    a = ap.parse_args(argv)
    if a.cmd == "steps":
        print("\n".join(steps.steps(a.qjs)))
        return 0
    if a.cmd == "digest":
        print(tree.digest(a.dir, tuple(a.part) if a.part else tree.PARTS))
        return 0
    runs = []
    for path in (a.linux_log, a.nonos_log):
        with open(path, encoding="utf-8", errors="replace") as f:
            failing, totals = parse.read(f.read())
        if totals is None:
            print(f"nonos_test262: {path} has no Result line: the run did not finish", file=sys.stderr)
            return 1
        runs.append((failing, totals))
    r = compare.compare(*runs)
    print(json.dumps(r, indent=1) if a.json else "\n".join(compare.lines(r)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
