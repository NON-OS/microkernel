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
"""The night of the drafter on the booted image (`[TIDE-TRAIN]`, capsule_tide
gate_train.rs): the lessons and examples, held-out acceptance before and
after, whether a new adapter was kept, the milliseconds and the memory.
The speculative run after it is the draft table `<tier>/night` row."""

import re

TRAIN = re.compile(r"\[TIDE-TRAIN\] class (\S+) (\S+): (\d+) lessons, (\d+) examples learned, "
                   r"held-out (\d+) -> (\d+) of (\d+); (kept adapter \S+|kept what it had); "
                   r"(\d+) ms, (\d+) MiB")


def trains(serial_text):
    """[(class, tier, lessons, learned, before, after, held, kept, ms, mib)]."""
    return [(m[1], m[2], int(m[3]), int(m[4]), int(m[5]), int(m[6]), int(m[7]), m[8],
             int(m[9]), int(m[10])) for m in TRAIN.finditer(serial_text)]


def train_table(results):
    """results: [(class, memory, rc, serial_text)] as one markdown table, or
    nothing when no class ran a night."""
    out = ["| Class | Model | Lessons | Examples | Held-out (before / after) | Drafter "
           "| Training ms | MiB |", "|---|---|---|---|---|---|---|---|"]
    for name, _, _, text in results:
        for _, tier, lessons, learned, before, after, held, kept, ms, mib in trains(text):
            out.append(f"| {name} | {tier} | {lessons} | {learned} | {before} / {after} of {held} "
                       f"| {kept} | {ms} | {mib} |")
    return "\n".join(out) + "\n" if len(out) > 2 else ""
