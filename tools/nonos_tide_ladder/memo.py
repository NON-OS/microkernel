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
"""The class lines of the gate from the serial log of each class, as a table."""
"""The gate memo runs (`[TIDE-MEMO]`, capsule_tide gate_memo.rs): one
request asked twice, the second answered from the memo of the engine with no
wave and the same tokens."""

import re

MEMO = re.compile(r"\[TIDE-MEMO\] class (\S+) (\S+): (\d+) tokens in (\d+) ms over (\d+) waves; "
                  r"again in (\d+) ms over (\d+) waves, (answered from the memo|computed again); "
                  r"(the same|different) tokens")


def memos(serial_text):
    """[(class, tier, tokens, first_ms, first_waves, again_ms, again_waves, answered, same)]."""
    return [(m[1], m[2], int(m[3]), int(m[4]), int(m[5]), int(m[6]), int(m[7]),
             m[8] == "answered from the memo", m[9] == "the same") for m in MEMO.finditer(serial_text)]


def memo_table(results):
    """results: [(class, memory, rc, serial_text)] as one markdown table, or
    nothing when no class ran one."""
    out = ["| Class | Model | Tokens | First (ms, waves) | Again (ms, waves) | Answered | Tokens |",
           "|---|---|---|---|---|---|---|"]
    for name, _, _, text in results:
        for _, tier, n, fm, fw, am, aw, answered, same in memos(text):
            out.append(f"| {name} | {tier} | {n} | {fm}, {fw} | {am}, {aw} "
                       f"| {'from the memo' if answered else 'computed again'} "
                       f"| {'the same' if same else 'different'} |")
    return "\n".join(out) + "\n" if len(out) > 2 else ""
