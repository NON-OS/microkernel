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


# A boot that ran to its end: its patterns seen, or its own exit 0.
RAN = ("seen", "exited 0", "planned")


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
    return how if how in ("planned", "exited 0") else f"build {how}"


def boot(b, bound, dry, build_bound=None):
    """The boot, after its own build when it has one and the build is asked
    for (build_bound); the build bound is never that of the boot."""
    if b.build and build_bound:
        print(f"selftest: {b.name} build: (in {b.cwd}) {shlex.join(b.build)}", flush=True)
        if not dry:
            how = start(f"{b.name} build", b.build, os.devnull, [], 0, build_bound, b.cwd, b.env)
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


def verdict(results, check_rc, planned):
    """0 every boot of the plan (`planned`, by name) ran and the checker
    passed; 1 the checker failed, a boot did not run to its end, a planned
    boot has no result, or no boot ran at all; 2 a build failed or a tool
    could not start."""
    for name, how in results:
        print(f"selftest: {name}: {how}")
    for name in planned:
        if name not in {n for n, _ in results}:
            print(f"selftest: {name}: did not run")
    if any(how.startswith(("build ", "cannot start")) for _, how in results) or check_rc == 2:
        return 2
    ran = {n for n, h in results if h in RAN}
    return 0 if check_rc == 0 and results and all(h in RAN for _, h in results) \
        and set(planned) <= ran else 1
