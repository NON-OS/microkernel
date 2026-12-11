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
"""nonos_wasm_spec compare LINUX_LOG NONOS_LOG [--json]: the spec tests on
NONOS held against Linux; refused when either log has no assertion."""

import argparse
import json
import sys

from . import spec


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_wasm_spec", description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    c = sub.add_parser("compare")
    c.add_argument("linux_log")
    c.add_argument("nonos_log")
    c.add_argument("--json", action="store_true")
    a = ap.parse_args(argv)
    runs = []
    for path in (a.linux_log, a.nonos_log):
        with open(path, encoding="utf-8", errors="replace") as f:
            got = spec.read(f.read())
        if not got:
            print(f"nonos_wasm_spec: {path} holds no assertion", file=sys.stderr)
            return 1
        runs.append(got)
    r = spec.compare(*runs)
    print(json.dumps(r, indent=1) if a.json else "\n".join(spec.lines(r)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
