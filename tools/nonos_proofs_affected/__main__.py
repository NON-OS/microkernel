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
"""Test the proof crates a unit reaches, or every one.

    python3 -m tools.nonos_proofs_affected [--base origin/main] [--list] [--fresh]
    python3 -m tools.nonos_proofs_affected --all        (the nightly run)

Each crate runs `cargo test --quiet --locked` in its own directory, all in
one target directory (NONOS_PROOFS_TARGET, by default target/proofs-host),
so what they share builds once. A crate that passed within a day on the same
inputs is named and not run again (passed.py); --fresh and --all run every
one. Exit 1 when any crate fails."""

import argparse
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

from . import affected, discover
from .passed import Passes


def needs_tpm(root):
    """The crates tools/nix/checks.nix runs against a software TPM."""
    text = (root / "tools/nix/checks.nix").read_text()
    line = next((l for l in text.splitlines() if l.strip().startswith("needsTpm =")), "")
    return {root / p for p in re.findall(r'"([^"]+)"', line)}


# The TPM crates start swtpm and drive it with tpm2-tools; a host with one and
# not the other fails dozens of tests on a missing binary, so both decide.
TPM_TOOLS = ("swtpm", "tpm2_pcrextend")


def command(root, crate, tpm):
    """cargo test, inside the dev shell for a TPM crate on a host without
    swtpm or tpm2-tools, which the shell carries on Linux."""
    test = ["cargo", "test", "--quiet", "--locked"]
    if crate in tpm and not all(shutil.which(t) for t in TPM_TOOLS):
        return ["nix", "develop", str(root), "--command", *test]
    return test


def roomy(target, floor=3 << 30):
    """Empty the shared target directory when its disk is down to `floor`
    free: the next crate rebuilds what it shares, which is slower than a
    full disk but never fails for one."""
    if target.is_dir() and shutil.disk_usage(target).free < floor:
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
    failed, start, tpm = [], time.monotonic(), needs_tpm(root)
    store = Path(env["CARGO_TARGET_DIR"] + "-passed")
    passes = None if fresh else Passes(root, store, os.environ, never=tpm)
    for crate in crates:
        t = time.monotonic()
        key = passes.key(crate) if passes else None
        at = passes.held(key) if key else None
        if at:
            print(f"proofs: same {crate.relative_to(root)} "
                  f"(passed at {time.strftime('%H:%M', time.localtime(at))} on the same inputs)")
            continue
        done = subprocess.run(command(root, crate, tpm), cwd=crate, env=env,
                              stdin=subprocess.DEVNULL, capture_output=True, text=True)
        name = crate.relative_to(root)
        print(f"proofs: {'ok  ' if done.returncode == 0 else 'FAIL'} {name} "
              f"({time.monotonic() - t:.0f} s)")
        roomy(Path(env["CARGO_TARGET_DIR"]))
        if done.returncode != 0:
            failed.append(name)
            print("\n".join((done.stdout + done.stderr).splitlines()[-15:]))
        elif key:
            passes.keep(key)
    print(f"proofs: {len(crates) - len(failed)} of {len(crates)} crates pass "
          f"in {time.monotonic() - start:.0f} s")
    return 1 if failed else 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--base", default="origin/main")
    ap.add_argument("--list", action="store_true", help="name the crates, run none")
    ap.add_argument("--all", action="store_true", help="every proof crate in the tree")
    ap.add_argument("--fresh", action="store_true", help="run a crate that passed already")
    a = ap.parse_args(argv)
    root = Path(__file__).resolve().parents[2]
    if a.all:
        crates = discover.crates(root)
    else:
        crates = affected.reached(root, affected.changed(root, a.base))
    if a.list:
        print("\n".join(str(c.relative_to(root)) for c in crates))
        return 0
    return run(root, crates, fresh=a.all or a.fresh)


if __name__ == "__main__":
    sys.exit(main())
