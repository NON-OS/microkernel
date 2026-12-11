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
"""nonos_libc_compare LINUX_LOG NONOS_LOG [--json]: libc-test on NONOS held
against the host baseline, test by test. Exits 1 when the NONOS log has no
verdict at all, so an empty or wrong log is not read as a result."""

import argparse
import json
import sys

from . import compare, parse


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_libc_compare", description=__doc__.split("\n\n")[0])
    ap.add_argument("linux_log")
    ap.add_argument("nonos_log")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--suite", default="libc-test",
                    help="the suite's name in the report: libc-test, or libcxx-test, whose runner is the same")
    a = ap.parse_args(argv)
    read = lambda p: open(p, encoding="utf-8", errors="replace").read()
    linux, _ = parse.verdicts(read(a.linux_log))
    nonos, _ = parse.verdicts(read(a.nonos_log))
    if not nonos:
        print(f"nonos_libc_compare: {a.nonos_log} holds no libc-test verdict", file=sys.stderr)
        return 1
    r = compare.compare(linux, nonos)
    print(json.dumps(r, indent=1) if a.json else "\n".join(compare.lines(r, a.suite)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
