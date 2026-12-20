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
"""Check the fuzz triage ledger, audit/fuzz-triage.md, and that no crash of a
fuzz run stays out of it past a day (row SEC-4).

  fuzz_triage.py [--root DIR] [--main REF] [--today YYYY-MM-DD] [--summary F]...

A row of the ledger names one failing input as the run record names it
(nonos-ci/fuzz_record.py), the day the run found it, the day it was
triaged, and where it went: a commit on main that fixes it, a row of
docs/security/holes.md, or another input of the ledger it duplicates. A
triage later than the day after the find fails, and so does a summary.json
of a run whose crash is not in the ledger once a day has passed since the
run. Exit 0 when all holds, 1 with every reason, 2 on an unreadable file."""

import argparse
import datetime
import json
import re
import subprocess
import sys

LEDGER = "audit/fuzz-triage.md"
HOLES = "docs/security/holes.md"
INPUT = re.compile(r"[\w./-]+/fuzz/artifacts/[\w.-]+/(crash|leak|timeout|oom)-[0-9a-f]+$")
DAY = datetime.timedelta(days=1)


def day(text):
    try:
        return datetime.date.fromisoformat(text)
    except ValueError:
        return None


def rows(text):
    """{input: (found, triaged, outcome)} from the rows of the ledger table."""
    out = {}
    for line in text.splitlines():
        c = [x.strip().strip("`") for x in line.strip().strip("|").split("|")]
        if line.lstrip().startswith("|") and len(c) == 4 and INPUT.match(c[0]):
            out[c[0]] = (c[1], c[2], c[3])
    return out


def on_main(root, main, commit):
    return subprocess.run(["git", "merge-base", "--is-ancestor", commit, main], cwd=root,
                          capture_output=True).returncode == 0


def ledger_problems(ledger, holes_text, root, main):
    holes = set(re.findall(r"^\| *(H-\d+) *\|", holes_text, re.M))
    out = []
    for key, (found, triaged, outcome) in ledger.items():
        f, t = day(found), day(triaged)
        if not f or not t:
            out.append(f"{key}: found and triaged are YYYY-MM-DD")
            continue
        if t < f or t - f > DAY:
            out.append(f"{key}: triaged {triaged}, more than a day after {found}")
        fix = re.match(r"fixed ([0-9a-f]{40})$", outcome)
        dup = re.match(r"duplicate of (\S+)$", outcome)
        if fix and not on_main(root, main, fix.group(1)):
            out.append(f"{key}: fixed by {fix.group(1)[:12]}, not a commit on {main}")
        elif re.match(r"H-\d+$", outcome) and outcome not in holes:
            out.append(f"{key}: {outcome} is not a row of {HOLES}")
        elif dup and (dup.group(1) not in ledger or ledger[dup.group(1)][2].startswith("duplicate")):
            out.append(f"{key}: duplicate of {dup.group(1)}, not a triaged input of the ledger")
        elif not (fix or dup or re.match(r"H-\d+$", outcome)):
            out.append(f"{key}: outcome is fixed <commit>, H-NN or duplicate of <input>")
    return out


def run_problems(record, ledger, today):
    """(problems, pending): crashes past a day with no row, and those within it."""
    found = day(record.get("date", "")[:10])
    out, pending = [], []
    for t in record.get("targets", []):
        for crash in t.get("crashes", []):
            if crash in ledger:
                continue
            if found is None or today - found > DAY:
                out.append(f"{crash}: found {found}, not triaged")
            else:
                pending.append(crash)
    return out, pending


def read(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except OSError as e:
        print(f"fuzz triage: cannot read {path}: {e.strerror}", file=sys.stderr)
        raise SystemExit(2)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", default=".")
    ap.add_argument("--main", default="origin/main")
    ap.add_argument("--today", type=datetime.date.fromisoformat, default=datetime.datetime.now(datetime.timezone.utc).date())
    ap.add_argument("--summary", action="append", default=[], help="a summary.json of a fuzz run")
    a = ap.parse_args(argv)
    ledger = rows(read(f"{a.root}/{LEDGER}"))
    bad = ledger_problems(ledger, read(f"{a.root}/{HOLES}"), a.root, a.main)
    pending = []
    for path in a.summary:
        try:
            record = json.loads(read(path))
        except ValueError:
            print(f"fuzz triage: {path} is not JSON", file=sys.stderr)
            return 2
        more, wait = run_problems(record, ledger, a.today)
        bad += more
        pending += wait
    for p in bad:
        print(f"fuzz triage: {p}")
    for p in pending:
        print(f"fuzz triage: note: {p} found within the day, not yet triaged")
    print(f"fuzz triage: {len(ledger)} inputs in the ledger, {'fail' if bad else 'every one holds'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
