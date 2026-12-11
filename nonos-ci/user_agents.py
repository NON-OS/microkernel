#!/usr/bin/env python3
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
"""No HTTP request this tree builds names NONOS in its User-Agent.

The name of a tool in the header (`nonos`, `nonos-nym`, ...) told every server
and every Tor or Nym exit which machine and which tool asked. Every tool sends
nonos_user_agent::TOOL instead, and the browser its own. This fails on a
`User-Agent:` header text in the Rust or C sources of userland/ and src/ that
names nonos, nox or a NONOS tool, tests and proofs crates aside.

    python3 nonos-ci/user_agents.py
"""
import os
import re
import sys

ROOTS = ("userland", "src")
SKIP_DIRS = {"vendor", "target", "tests", ".git"}
HEADER = re.compile(r"User-Agent:\s*([^\\\"\r\n{]+)", re.I)
NAMING = re.compile(r"nonos|nØnos|\bnox\b", re.I)


def scanned():
    for root in ROOTS:
        for d, dirs, files in os.walk(root):
            dirs[:] = [x for x in dirs if x not in SKIP_DIRS and not x.endswith("_proofs")]
            for f in files:
                if f.endswith((".rs", ".c", ".h")) and "test" not in f:
                    yield os.path.join(d, f)


def main():
    bad = []
    for path in scanned():
        with open(path, encoding="utf-8", errors="replace") as fh:
            for n, line in enumerate(fh, 1):
                for m in HEADER.finditer(line):
                    if NAMING.search(m.group(1)):
                        bad.append("%s:%d: User-Agent %s" % (path, n, m.group(1).strip()))
    if bad:
        print("\n".join(bad), file=sys.stderr)
        return 1
    print("ok no request names NONOS in its User-Agent")
    return 0


if __name__ == "__main__":
    sys.exit(main())
