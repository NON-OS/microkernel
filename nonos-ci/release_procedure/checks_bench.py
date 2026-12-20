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
"""Reading back what was run away from this host: the summary of the full
gate (REL-8), and the assets the release workflow published (REL-5).

A bench step with nothing handed back prints its job, as before. Given the
summary.txt of tools/kvm-host/gate.sh, the step passes only when that run
was of this very commit, finished, and every step the gate runs passed;
a skipped or missing step is not passed."""

from .shell import run, tail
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


def assets(ctx):
    """The assets of the published release, checked by
    nonos-ci/release_verify.py as a person who downloads them checks them."""
    where = ctx.opts.assets
    if not where:
        return None
    code, out = run(ctx, "rel5-assets", ["python3", "nonos-ci/release_verify.py", where])
    return Result(PASSED if code == 0 else FAILED, [f"exit {code}"] + tail(out, 3))
