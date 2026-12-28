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
"""Test the lanes a unit reaches, or every one: each proof crate and each
crate tools/nix/test-lanes.json names, with its arguments (discover.py).

    python3 -m tools.nonos_proofs_affected [--base origin/main] [--list] [--fresh]
    python3 -m tools.nonos_proofs_affected --all        (the nightly run)

Each crate runs `cargo test --quiet --locked` in its own directory, all in
one target directory (NONOS_PROOFS_TARGET, by default target/proofs-host),
so what they share builds once; the builds follow each other and the tests
run side by side within the machine's jobs and memory (pool.py). A crate
that passed within a day on the same inputs is named and not run again
(passed.py); --fresh and --all run every one. Exit 1 when any crate fails."""

import argparse
import os
import shutil
import sys
import time
from pathlib import Path

from . import affected, budget, discover, pool, state
from .passed import Passes
from .pool import command, needs_box, needs_tpm  # noqa: F401  (named by the tests)


def roomy(target):
    """Empty the shared target directory, whose disk is down to 3 GiB
    free: the next crate rebuilds what it shares, which is slower than a
    full disk but never fails for one."""
    shutil.rmtree(target, ignore_errors=True)


def run(root, crates, fresh=True):
    env = dict(os.environ)
    env.setdefault("NONOS_PROOFS_TARGET", str(root / "target" / "proofs-host"))
    env["CARGO_TARGET_DIR"] = env["NONOS_PROOFS_TARGET"]
    # A test needs neither incremental state nor debug info, and the two are
    # most of the size of a target directory: a unit that reaches every crate
    # linking libc filled the disk of a build host with them.
    env.setdefault("CARGO_INCREMENTAL", "0")
    env.setdefault("CARGO_PROFILE_DEV_DEBUG", "0")
    env.setdefault("CARGO_PROFILE_TEST_DEBUG", "0")
    # opt-level 1 keeps overflow checks and debug assertions, which the proofs
    # rely on, and runs the exhaustive loops tens of times faster: apps_proofs
    # took over 15 minutes for one test at 0 and 46 s for every test at 1.
    env.setdefault("CARGO_PROFILE_DEV_OPT_LEVEL", "1")
    env.setdefault("CARGO_PROFILE_TEST_OPT_LEVEL", "1")
    start, tpm = time.monotonic(), needs_tpm(root)
    store = Path(env["CARGO_TARGET_DIR"] + "-passed")
    passes = None if fresh else Passes(root, store, os.environ, never=tpm)
    keys, pending = {}, []
    for crate in crates:
        name = discover.as_lane(crate, root).name
        key = passes.key(crate) if passes else None
        at = passes.held(key) if key else None
        if at:
            print(f"proofs: same {name} "
                  f"(passed at {time.strftime('%H:%M', time.localtime(at))} on the same inputs)")
            continue
        keys[name] = key
        pending.append(crate)
    d = state.directory(root)
    history = state.load(d, "times.json")
    jobs, memory = budget.budget()
    print(f"proofs: {len(pending)} crates to run, {jobs} jobs, {memory >> 20} MiB for tests")
    results = pool.run_all(root, pending, env, tpm, jobs, memory, history, empty=roomy, box=needs_box(root))
    state.save(d, "times.json", history)
    for r in results:
        if r.ok and keys.get(r.name):
            passes.keep(keys[r.name])
    passed = sum(r.ok for r in results) + len(crates) - len(pending)
    # Named last too: a reader of the last lines alone sees which failed.
    failed = "".join(f"; FAIL {r.name}" for r in results if not r.ok)
    print(f"proofs: {passed} of {len(crates)} crates pass "
          f"in {time.monotonic() - start:.0f} s{failed}")
    # Each failing test with its panic lines, last, beside the FAIL: a log
    # that keeps only its end still says which test failed and why.
    for r in results:
        for test, lines in r.why:
            print(f"proofs: FAIL {r.name} {test}")
            for line in lines:
                print(f"proofs:   {line}")
    return 0 if passed == len(crates) and len(results) == len(pending) else 1


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--base", default="origin/main")
    ap.add_argument("--list", action="store_true", help="name the crates, run none")
    ap.add_argument("--all", action="store_true", help="every test lane in the tree")
    ap.add_argument("--fresh", action="store_true", help="run a crate that passed already")
    a = ap.parse_args(argv)
    root = Path(__file__).resolve().parents[2]
    if a.all:
        crates = discover.lanes(root)
    else:
        crates = affected.reached(root, affected.changed(root, a.base))
    if a.list:
        print("\n".join(discover.as_lane(c, root).name for c in crates))
        return 0
    return run(root, crates, fresh=a.all or a.fresh)


if __name__ == "__main__":
    sys.exit(main())
