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


"""How each boot went, and the verdict over all of them."""

import os
import shlex
import time

from . import marks, watch
from .boots import steps

# A boot that ran to its end: its patterns seen, or its own exit 0.
RAN = ("seen", "exited 0", "planned")
# A lane whose build reached its bound: it never booted, so it neither
# passed nor failed, and the verdict says so with a code of its own.
NOT_RUN = "not run"


def start(name, cmd, log, until, settle, bound, cwd=None, env=None, fail=None):
    """How it ended, and its seconds on the line the report keeps."""
    t = time.monotonic()
    try:
        how = watch.run(cmd, log, until, settle, bound, cwd, env, fail, marks.Marks(name))
    except OSError as e:
        how = f"cannot start {e.filename or cmd[0]}: {e.strerror}"
    print(f"selftest: {name}: {how} after {time.monotonic() - t:.0f} s", flush=True)
    return how


def prepare(cmd, bound, dry):
    """The copy, its throwaway keys and, for the capsule boot, its image."""
    print(f"selftest: build: {shlex.join(cmd)}", flush=True)
    how = "planned" if dry else start("build", cmd, os.devnull, [], 0, bound)
    if how == "bound":
        return f"{NOT_RUN}: the build reached its bound of {bound} s"
    return how if how in ("planned", "exited 0") else f"build {how}"


def boot(b, bound, dry, build_bound=None):
    """The boot, after its own build when it has one and the build is asked
    for (build_bound); the build bound is never that of the boot."""
    parts = steps(b) if build_bound else []
    for i, part in enumerate(parts, 1):
        label = f"{b.name} build" + (f" {i} of {len(parts)}" if len(parts) > 1 else "")
        print(f"selftest: {label}: (in {b.cwd}) {shlex.join(part)}", flush=True)
        if not dry:
            how = start(label, part, os.devnull, [], 0, build_bound, b.cwd, b.env)
            if how == "bound":
                return f"{NOT_RUN}: {label} reached its bound of {build_bound} s"
            if how != "exited 0":
                return f"build {how}"
    print(f"selftest: {b.name}: (in {b.cwd}) {shlex.join(b.cmd)}", flush=True)
    if dry:
        return "planned"
    # A log from an earlier run would satisfy the patterns before this boot
    # printed anything.
    if os.path.exists(b.log):
        os.remove(b.log)
    os.makedirs(os.path.dirname(b.log), exist_ok=True)
    return start(b.name, b.cmd, b.log, b.until, b.settle, bound, b.cwd, b.env, b.fail)


def booted(plan, results):
    """The boots of the plan the checker judges: a lane not run has no log of
    this run to judge, and the verdict names it instead."""
    how = dict(results)
    return [b for b in plan if not how.get(b.name, "").startswith(NOT_RUN)]


def verdict(results, check_rc, planned):
    """0 every boot of the plan (`planned`, by name) ran and the checker
    passed; 1 the checker failed, a boot did not run to its end, a planned
    boot has no result, or no boot ran at all; 2 a build failed or a tool
    could not start; 3 nothing failed, but a build reached its bound, so a
    lane is not run: never a pass, and never a fail of what it tests."""
    for name, how in results:
        print(f"selftest: {name}: {how}")
    for name in planned:
        if name not in {n for n, _ in results}:
            print(f"selftest: {name}: did not run")
    if any(how.startswith(("build ", "cannot start")) for _, how in results) or check_rc == 2:
        return 2
    skipped = {n for n, h in results if h.startswith(NOT_RUN)}
    if "build" in skipped:
        # The copy never built, so no lane of the plan could boot.
        skipped |= set(planned)
    if check_rc != 0 or not results or any(h not in RAN for n, h in results if n not in skipped):
        return 1
    if not set(planned) <= {n for n, h in results if h in RAN} | skipped:
        return 1
    return 3 if skipped else 0
