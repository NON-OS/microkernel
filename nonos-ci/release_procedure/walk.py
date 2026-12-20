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
"""Walking the steps: what a dry run and a live run each do at every verdict.

A dry run goes through every step, so one pass shows the whole procedure
and everything still in the way. A live run stops where a release has to
stop: at a check that failed, at a row that is blocked, and at every owner
step, which it prints and then leaves to the owner; the next live run
starts after it with --from. Bench steps print their job in both modes; a
live run then stops, since nothing after them is fit to cut without it,
unless the run was given the result of the job and reads it as passed."""

from .step import BENCH, BLOCKED, CHECK, FAILED, OWNER, SKIPPED, Result

# Exit codes: 0 nothing failed, 1 a check failed, 2 wrong arguments,
# 3 a live run stopped for the owner, the bench or a blocked row.
OK, BROKEN, STOPPED = 0, 1, 3


def verdict(step, ctx):
    if step.id in ctx.opts.skip:
        return Result(SKIPPED, ["skipped on the command line"])
    if step.kind == CHECK:
        return step.run(ctx)
    # A bench step reads back what the bench handed over, when it was.
    handed = step.run(ctx) if step.run else None
    if handed:
        return handed
    return Result(OWNER if step.kind == OWNER else BENCH, list(step.hand))


def walk(steps, ctx, say):
    """Run the steps from ctx.opts.start; (exit code, [(step, result)])."""
    done, start = [], [s.id for s in steps].index(ctx.opts.start)
    for step in steps[start:]:
        result = verdict(step, ctx)
        done.append((step, result))
        say(step, result)
        if ctx.opts.live and result.verdict in (BLOCKED, OWNER, BENCH):
            return STOPPED, done
        if ctx.opts.live and result.verdict == FAILED:
            return BROKEN, done
    failed = any(r.verdict == FAILED for _, r in done)
    return (BROKEN if failed else OK), done
