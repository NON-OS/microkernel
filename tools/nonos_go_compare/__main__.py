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
"""Compare a NONOS Go test report with Linux package and test events.

Refuse an empty input or a Linux package run without a terminal verdict.
"""

import argparse
import json
import sys

from . import compare, read


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_go_compare", description=__doc__.split("\n\n")[0])
    ap.add_argument("nonos_report")
    ap.add_argument("linux_events")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args(argv)
    with open(a.nonos_report) as f:
        non = read.nonos(json.load(f))
    with open(a.linux_events, encoding="utf-8", errors="replace") as f:
        lin = read.linux(f.read())
    for side, got in (("NONOS report", non), ("Linux events", lin)):
        if not got:
            print(f"nonos_go_compare: the {side} hold no package", file=sys.stderr)
            return 1
    unfinished = sorted(p for p, result in lin.items() if result["status"] == "unfinished")
    if unfinished:
        print(f"nonos_go_compare: Linux packages without a verdict: {', '.join(unfinished)}", file=sys.stderr)
        return 1
    r = compare.compare(lin, non)
    print(json.dumps(r, indent=1) if a.json else "\n".join(compare.lines(r)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
