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
"""The CMP-APP table of a run, GNOME or NONOS: each figure in walk order,
the runs that reached it, and its median and range."""


def table(runs, reps):
    """Per label in walk order: the runs that reached it, median and range."""
    order, got = [], {}
    for figures, _ in runs:
        for label, s in figures:
            if label not in got:
                order.append(label)
            got.setdefault(label, []).append(s)
    out = ["| Step | Runs | Seconds, median (range) |", "|---|---|---|"]
    for label in order:
        v = sorted(got[label])
        out.append(f"| {label} | {len(v)} of {reps} | {v[len(v) // 2]:.2f} ({v[0]:.2f}-{v[-1]:.2f}) |")
    stopped = [f"repetition {i + 1}: {why}" for i, (_, stops) in enumerate(runs) for why in stops]
    return "\n".join(out) + "\n" + "".join(f"\n- {s}" for s in stopped) + "\n"
