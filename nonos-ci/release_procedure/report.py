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
"""What a run says as it goes, and the summary it leaves in the run directory.

The summary has one line per step, so two runs compare line by line, and
its first line names the format, the commit and the mode."""

import os

FORMAT = "nonos.release-procedure.v1"


def line(step, result):
    return f"{step.id:<10} {result.verdict:<8} {step.rows:<13} {step.what}"


def say(step, result):
    print(line(step, result), flush=True)
    for l in result.lines:
        print(f"           {l}", flush=True)


def listing(steps):
    return "\n".join(f"{s.id:<10} {s.kind:<6} {s.rows:<13} {s.what}" for s in steps)


def hands(steps):
    """The checklist of what only the owner or the bench does, in order, from
    the same text a run prints at each such step."""
    out = []
    for s in steps:
        if s.hand:
            out.append(f"[ ] {s.id} ({s.rows}): {s.what}")
            out += [f"    {l.strip()}" for l in s.hand]
    return "\n".join(out)


def summary(out, commit, live, code, done):
    mode = "live" if live else "dry run"
    text = [f"{FORMAT} commit {commit} {mode} exit {code}"]
    text += [line(s, r) for s, r in done]
    counts = {}
    for _, r in done:
        counts[r.verdict] = counts.get(r.verdict, 0) + 1
    text.append(", ".join(f"{n} {v}" for v, n in sorted(counts.items())))
    with open(os.path.join(out, "summary.txt"), "w") as f:
        f.write("\n".join(text) + "\n")
    return text[-1]
