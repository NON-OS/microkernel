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
"""Reading back what the bench ran: the summary of the full gate (REL-8).

A bench step with nothing handed back prints its job, as before. Given the
summary.txt of tools/kvm-host/gate.sh, the step passes only when that run
was of this very commit, finished, and every step the gate runs passed;
a skipped or missing step is not passed."""

from .step import FAILED, PASSED, Result

# The steps tools/kvm-host/gate.sh runs, in its order.
GATE_STEPS = ("static", "image", "selftest", "city-image", "city")


def gate_lines(text, commit):
    """The reasons a gate summary does not pass this commit; [] when it does."""
    lines = text.splitlines()
    out = []
    if not lines or lines[0] != f"commit {commit}":
        out.append(f"the summary is of {lines[0][7:19] if lines else 'nothing'}, not {commit[:12]}")
    if not any(l.startswith("finished ") for l in lines):
        out.append("the gate did not finish")
    verdicts = {l.split()[0]: l.split()[1] for l in lines if len(l.split()) > 1}
    for name in GATE_STEPS:
        if verdicts.get(name) != "passed":
            out.append(f"{name}: {verdicts.get(name, 'not run')}")
    return out


def gate(ctx):
    path = ctx.opts.gate_summary
    if not path:
        return None
    try:
        with open(path, encoding="utf-8") as f:
            text = f.read()
    except OSError as e:
        return Result(FAILED, [f"cannot read {path}: {e.strerror}"])
    bad = gate_lines(text, ctx.commit)
    return Result(FAILED, bad) if bad else Result(PASSED, [f"{path}: every gate step passed"])
