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
"""Compare libc, libc++ or CPython test verdicts against completed Linux results."""
"""libc-test in boots of a bounded length. A whole run, about 32 rounds of
about 8 minutes after setup (userland/nonos_musl/test/libc-test.steps),
does not fit one runner step, and each boot starts from a new disk, so the
runner keeps no place from one boot to the next. A boot here runs a given
number of rounds from a given test: its first round starts the runner at
that index (runner.c takes it as its argument), the rest resume within the
boot. `next` reads the serial logs so far and says where the next boot
starts: one past the last test begun, a test begun and not finished being
left as it ended, or done once a summary is in.

    python3 -m nonos_libc_compare.rounds steps --from N --rounds R > boot.steps
    python3 -m nonos_libc_compare.rounds next serial-1.log serial-2.log
"""

import argparse
import re
import sys
from pathlib import Path

from .parse import ANSI, PREFIX, SUMMARY

STEPS = Path(__file__).resolve().parents[2] / "userland/nonos_musl/test/libc-test.steps"
RESUME = "type:libc-test resume"
BEGUN = re.compile(PREFIX + r"RUN (\d+) \S+\s*$")


def split(lines):
    """The setup steps and one round: the round is the lines from the
    unlock before the first resume up to and with its screenshot."""
    at = lines.index(RESUME)
    start = at - 5
    end = next(i for i in range(at, len(lines)) if lines[i].startswith("shot:"))
    return lines[:start], lines[start:end + 1]


def steps(lines, start, rounds):
    """Setup, then `rounds` rounds, the first from test `start`."""
    if start < 0 or rounds < 1:
        raise ValueError("a boot starts at a test index of 0 or more and runs one round or more")
    setup, one = split(lines)
    out = list(setup)
    for n in range(1, rounds + 1):
        for line in one:
            if line == RESUME and n == 1 and start > 0:
                line = f"type:libc-test {start}"
            elif line.startswith("shot:"):
                line = f"shot:run-{n:02d}"
            out.append(line)
    return out


def next_start(texts):
    """The test the next boot starts from, or None when the run is done."""
    last = -1
    for text in texts:
        for raw in text.splitlines():
            line = ANSI.sub("", raw).strip()
            if SUMMARY.match(line):
                return None
            m = BEGUN.match(line)
            if m:
                last = max(last, int(m.group(1)))
    return last + 1


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_libc_compare.rounds", description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("steps", help="the steps of one boot")
    s.add_argument("--from", dest="start", type=int, default=0)
    s.add_argument("--rounds", type=int, required=True)
    n = sub.add_parser("next", help="where the next boot starts, or done")
    n.add_argument("logs", nargs="+", type=Path)
    a = ap.parse_args(argv)
    if a.cmd == "steps":
        lines = [l.strip() for l in STEPS.read_text().splitlines()]
        print("\n".join(steps([l for l in lines if l and not l.startswith("#")], a.start, a.rounds)))
        return 0
    at = next_start(p.read_text(encoding="utf-8", errors="replace") for p in a.logs)
    print("done" if at is None else at)
    return 0


if __name__ == "__main__":
    sys.exit(main())
