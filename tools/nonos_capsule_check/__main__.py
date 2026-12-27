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

"""cargo check, for x86_64-nonos-user, of every capsule a unit reaches.

    python3 -m tools.nonos_capsule_check [--base origin/main] [--slug SLUG...] [--all] [--jobs N]

A capsule is reached when its crate, a path dependency of it, or a file it
mounts or embeds changed since BASE. The checks run side by side, each
worker in a target directory of its own under target/capsule-check, so the
core and alloc it builds serve every capsule it takes next. A capsule that
needs an input only the image build makes is named as unchecked, with that
input, and never counted as passed; when only a build script wanted it, for
a release build alone, the capsule is checked again in the debug profile
and its line says so. Exit 1 when any capsule fails."""

import argparse
import os
import queue
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from tools.nonos_capsule_check import check

ROOT = Path(__file__).resolve().parents[2]


def attempt(root, e, target_dir, timeout, release):
    """(exit code, output) of the cargo check of `e`."""
    r = subprocess.run(check.command(root, e, release), cwd=Path(root) / e["dir"],
                       env=check.environment(target_dir, release), capture_output=True, text=True,
                       timeout=timeout, check=False)
    return r.returncode, r.stdout + r.stderr


def run(root, entries, jobs, timeout):
    """[(entry, state, detail, seconds)] in the order of `entries`."""
    dirs = queue.Queue()
    for k in range(jobs):
        dirs.put(Path(root) / "target" / "capsule-check" / f"w{k}")

    def one(e):
        lacks = check.std_layer(root, e)
        if lacks:
            return e, "unchecked", lacks, 0.0
        d, start = dirs.get(), time.monotonic()
        try:
            rc, out = attempt(root, e, d, timeout, True)
            state, detail = check.verdict(rc, out)
            if check.release_only(rc, out):
                rc, out = attempt(root, e, d, timeout, False)
                state, detail = check.verdict(rc, out)
                if state == "passed":
                    detail = check.DEBUG
                elif state == "failed":
                    detail = f"in the debug profile:\n{detail}"
        except subprocess.TimeoutExpired:
            state, detail = "failed", f"no answer within {timeout} s"
        finally:
            dirs.put(d)
        return e, state, detail, time.monotonic() - start

    with ThreadPoolExecutor(jobs) as pool:
        return list(pool.map(one, entries))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--base", default="origin/main")
    ap.add_argument("--slug", action="append", default=[], help="check this capsule, reached or not")
    ap.add_argument("--all", action="store_true", help="every capsule of the catalogue")
    ap.add_argument("--jobs", type=int, default=os.cpu_count() or 2)
    ap.add_argument("--timeout", type=int, default=900, help="seconds one check may take")
    a = ap.parse_args(argv)
    every = check.capsules(ROOT)
    if a.all:
        entries = every
    elif a.slug:
        entries = [e for e in every if e["slug"] in a.slug]
        unknown = sorted(set(a.slug) - {e["slug"] for e in entries})
        if unknown:
            sys.exit(f"capsule-check: no capsule built for {check.TARGET} is called {', '.join(unknown)}")
    else:
        entries = check.reached(ROOT, every, check.changed(ROOT, a.base))
    if not entries:
        print(f"capsule-check: the unit reaches no capsule built for {check.TARGET}")
        return 0
    print(f"capsule-check: {len(entries)} capsules, {a.jobs} side by side")
    start = time.monotonic()
    results = run(ROOT, entries, max(1, a.jobs), a.timeout)
    tally = {"passed": 0, "unchecked": 0, "failed": 0}
    for e, state, detail, took in results:
        tally[state] += 1
        if state == "passed":
            print(f"capsule-check: ok   {e['slug']} ({took:.0f} s{', ' + detail if detail else ''})")
        elif state == "unchecked":
            print(f"capsule-check: unchecked {e['slug']}: needs {detail}, which only the image build makes")
        else:
            print(f"capsule-check: FAIL {e['slug']}")
            print("\n".join(f"    {line}" for line in detail.splitlines()))
    print(f"capsule-check: {tally['passed']} passed, {tally['unchecked']} unchecked, {tally['failed']} failed "
          f"in {time.monotonic() - start:.0f} s")
    return 1 if tally["failed"] else 0


if __name__ == "__main__":
    sys.exit(main())
