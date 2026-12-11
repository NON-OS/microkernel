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
"""The speculative runs of the gate (`[TIDE-DRAFT]`, capsule_tide
gate_draft.rs): each member decoding alone and with the draft of the class,
the speedup, and how much of the output the draft proposed and the wave
kept."""

import re

DRAFT = re.compile(r"\[TIDE-DRAFT\] class (\S+) (\S+) with (\S+): k (\d+), (\d+) tokens in (\d+) ms, "
                   r"(\S+) tokens/s; without (\d+) ms, (\S+) tokens/s; speedup (\S+); "
                   r"drafted (\d+) of (\d+) tokens \((\d+)%\), (\S+) tokens a wave")
FAILED = re.compile(r"\[TIDE-DRAFT\] class (\S+) (\S+) with (\S+): failed at (\S+): errno (-?\d+)")


def drafts(serial_text):
    """[(class, tier, draft, k, with_rate, without_rate, speedup, kept_pct, per_wave)]."""
    return [(m[1], m[2], m[3], int(m[4]), m[7], m[9], m[10], int(m[13]), m[14])
            for m in DRAFT.finditer(serial_text)]


def draft_table(results):
    """results: [(class, memory, rc, serial_text)] as one markdown table,
    or nothing when no class ran a draft."""
    out = ["| Class | Model | Draft | k | Decode tokens/s (with / without) | Speedup "
           "| Drafted and kept | Tokens a wave |", "|---|---|---|---|---|---|---|---|"]
    for name, _, _, text in results:
        for _, tier, d, k, with_rate, without, speedup, kept, per_wave in drafts(text):
            out.append(f"| {name} | {tier} | {d} | {k} | {with_rate} / {without} | {speedup} "
                       f"| {kept}% | {per_wave} |")
        for m in FAILED.finditer(text):
            out.append(f"| {name} | {m[2]} | {m[3]} | - | failed at {m[4]}, errno {m[5]} "
                       "| - | - | - |")
    return "\n".join(out) + "\n" if len(out) > 2 else ""
