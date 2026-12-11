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
"""The gate copy-draft runs (`[TIDE-COPY]`, capsule_tide gate_copy.rs):
each coder editing a file of the tree, alone and with the file granted,
the speedup, the share of the answer copied and kept, and whether the two
answers are the same."""

import re

COPY = re.compile(r"\[TIDE-COPY\] class (\S+) (\S+): (\d+) tokens of a (\d+) token file; without "
                  r"(\d+) ms, (\S+) tokens/s; with (\d+) ms, (\S+) tokens/s; speedup (\S+); "
                  r"copied (\d+) of (\d+) tokens \((\d+)%\), (\S+) tokens a wave; "
                  r"(the same|different) tokens")
FAILED = re.compile(r"\[TIDE-COPY\] class (\S+) (\S+): failed at (\S+): errno (-?\d+)")


def copies(serial_text):
    """[(class, tier, file_tokens, without_rate, with_rate, speedup, kept_pct, per_wave, same)]."""
    return [(m[1], m[2], int(m[4]), m[6], m[8], m[9], int(m[12]), m[13], m[14] == "the same")
            for m in COPY.finditer(serial_text)]


def copy_table(results):
    """results: [(class, memory, rc, serial_text)] as one markdown table,
    or nothing when no class ran a copy."""
    out = ["| Class | Model | File tokens | Decode tokens/s (with / without) | Speedup "
           "| Copied and kept | Tokens a wave | Tokens |", "|---|---|---|---|---|---|---|---|"]
    for name, _, _, text in results:
        for _, tier, n, without, with_rate, speedup, kept, per_wave, same in copies(text):
            out.append(f"| {name} | {tier} | {n} | {with_rate} / {without} | {speedup} | {kept}% "
                       f"| {per_wave} | {'the same' if same else 'different'} |")
        for m in FAILED.finditer(text):
            out.append(f"| {name} | {m[2]} | - | failed at {m[3]}, errno {m[4]} | - | - | - | - |")
    return "\n".join(out) + "\n" if len(out) > 2 else ""
