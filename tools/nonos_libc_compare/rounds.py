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
"""libc-test, libcxx-test and CPython regrtest in boots of a bounded length. A whole run
(rounds of about 8 minutes for libc-test, 60 for regrtest, after
setup) does not fit one runner step, and each boot starts from a new disk,
so the runner keeps no place from one boot to the next. A boot here runs a
given number of rounds from a given test: its first round starts the
runner at that index (suites.py says how for each suite), the rest resume
within the boot, and the boot ends with the steps after the last round
of the file: the wait for the summary line, so a boot that never printed
it fails there. `next` reads the serial logs so far and says where the next boot
starts: one past the last test begun, a test begun and not finished being
left as it ended, or done once a summary is in.

    python3 -m nonos_libc_compare.rounds steps [--suite libcxx-test|zig-std|lua|ruby|perl|php|ocaml|java|kotlin|erlang|elixir|haskell|r|swift|cc|rustc|go|regrtest] --from N --rounds R > boot.steps
    python3 -m nonos_libc_compare.rounds next serial-1.log serial-2.log
"""

import argparse
import re
import sys
from pathlib import Path

from .parse import ANSI, PREFIX, SUMMARY_LINE
from .suites import SUITES

BEGUN = re.compile(PREFIX + r"RUN (\d+) \S+\s*$")


def split(lines, resume, lead=5):
    """The setup steps and one round: the round is the lines before the
    first resume (`lead` lines with the unlock, fewer where the round of a
    `rounds:` step opens with none, none for a runner that never resumes),
    never past the screenshot before it, up to and with its screenshot."""
    at = lines.index(resume)
    start = max([at - lead] + [i + 1 for i in range(at) if lead and lines[i].startswith("shot:")])
    end = next(i for i in range(at, len(lines)) if lines[i].startswith("shot:"))
    return lines[:start], lines[start:end + 1]


def tail(lines):
    """The steps after the screenshot of the last round: the verdict wait."""
    last = max(i for i, l in enumerate(lines) if l.startswith("shot:"))
    return lines[last + 1:]


def lines_of(suite):
    """The steps of the whole run of `suite`, comments and blanks left out;
    a `rounds:` step (nonos_drive/step.py) reads as the steps of its round."""
    raw = (l.strip() for l in suite.steps.read_text().splitlines())
    out = []
    for l in raw:
        if l.startswith("rounds:"):
            out.extend(l.split(":", 3)[3].split(";"))
        elif l and not l.startswith("#"):
            out.append(l)
    return out


def steps(suite, start, rounds):
    """Setup, then `rounds` rounds, the first from test `start`."""
    if start < 0 or rounds < 1:
        raise ValueError("a boot starts at a test index of 0 or more and runs one round or more")
    if suite.fresh and rounds != 1:
        raise ValueError("a runner that never resumes runs one round a boot")
    setup, one = split(lines_of(suite), suite.resume, 0 if suite.fresh else 5)
    out = list(setup)
    for n in range(1, rounds + 1):
        for line in one:
            if line == suite.resume and n == 1 and start > 0:
                out.extend(suite.start(start))
                continue
            if line.startswith("shot:"):
                line = f"shot:{suite.shot}-{n:02d}"
            out.append(line)
    return out + tail(lines_of(suite))


def next_start(texts):
    """The test the next boot starts from, or None when the run is done."""
    last = -1
    for text in texts:
        for raw in text.splitlines():
            line = ANSI.sub("", raw).strip()
            if SUMMARY_LINE.match(line):
                return None
            m = BEGUN.match(line)
            if m:
                last = max(last, int(m.group(1)))
    return last + 1


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_libc_compare.rounds", description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("steps", help="the steps of one boot")
    s.add_argument("--suite", choices=sorted(SUITES), default="libc-test")
    s.add_argument("--from", dest="start", type=int, default=0)
    s.add_argument("--rounds", type=int, required=True)
    n = sub.add_parser("next", help="where the next boot starts, or done")
    n.add_argument("logs", nargs="+", type=Path)
    a = ap.parse_args(argv)
    if a.cmd == "steps":
        print("\n".join(steps(SUITES[a.suite], a.start, a.rounds)))
        return 0
    at = next_start(p.read_text(encoding="utf-8", errors="replace") for p in a.logs)
    print("done" if at is None else at)
    return 0


if __name__ == "__main__":
    sys.exit(main())
