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
"""The verification figures of README are EVIDENCE.json (NKA-2026-039): the Lean
theorem count, the Kani harnesses and the proof crates, wherever README
states them, must be the numbers collect-evidence.sh derives. README says
they are those figures; this holds it to that."""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Each figure: where it sits in EVIDENCE.json, and how README writes it, in
# prose or as a row of the figures table. "Lean 4 theorems" is no count.
FIGURES = [
    (('lean_specification', 'theorems'), r'(?<!Lean )\b([\d,]+) theorems|theorems[^|\n]*\| \*\*([\d,]+)\*\*'),
    (('kani', 'harnesses'), r'(\d+) Kani harnesses|Kani harnesses[^|\n]*\| \*\*([\d,]+)\*\*'),
    (('runnable', 'proof_crates'), r'(\d+) proof\s+crates|[Pp]roof crates[^|\n]*\| \*\*([\d,]+)\*\*'),
]


def check(readme: str, evidence: dict) -> list:
    systems = evidence['proof_systems']
    fails = []
    for (group, key), pattern in FIGURES:
        want = systems[group][key]
        found = [int((a or b).replace(',', '')) for a, b in re.findall(pattern, readme)]
        if not found:
            fails.append('README states no %s.%s figure' % (group, key))
        for n in found:
            if n != want:
                fails.append('README says %d for %s.%s; EVIDENCE.json says %d' % (n, group, key, want))
    return fails


def main(argv: list) -> int:
    readme = Path(argv[1]) if len(argv) > 1 else ROOT / 'README.md'
    evidence = json.loads((ROOT / 'verification/evidence/EVIDENCE.json').read_text())
    fails = check(readme.read_text(), evidence)
    for f in fails:
        print('FAIL', f)
    print('readme figures: %d failure(s)' % len(fails))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
