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

"""Where the checkout and its copy live, and how a command runs in them.
Every module reads ROOT and TREE here, when it runs, so one place sets
them."""

import hashlib
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
TREE = ROOT / "target/dev/tree"
# Never copied: what a real checkout keeps beside the source.
KEEP_OUT = (".keys/", "nonos-bootloader/keys/", "target/", "result")


# What one rustc of a capsule build holds at its peak, and the share of the
# memory of the machine the build may take: a clean build of every capsule ran
# derivations side by side on every core and passed 8 GiB on a 4-core,
# 8 GiB machine.
RUSTC_GIB = 1.5
BUILD_SHARE = 0.75


def build_limits(cpus, mem_gib):
    """(max-jobs, cores) for nix on `cpus` CPUs and `mem_gib` of memory: as
    many derivations at once as memory holds at one rustc per core, each
    given the cores that leaves."""
    room = max(1, int(mem_gib * BUILD_SHARE / RUSTC_GIB))
    jobs = max(1, min(cpus, room) // 2)
    cores = max(1, min(cpus // jobs, room // jobs))
    return jobs, cores


def nix_config():
    """NIX_CONFIG with the limits of this machine after whatever it already
    holds; NONOS_BUILD_JOBS and NONOS_BUILD_CORES override them."""
    try:
        with open("/proc/meminfo") as f:
            kb = int(next(l for l in f if l.startswith("MemTotal:")).split()[1])
        jobs, cores = build_limits(os.cpu_count() or 1, kb / (1 << 20))
    except (OSError, StopIteration, ValueError):
        jobs, cores = 1, os.cpu_count() or 1
    jobs = os.environ.get("NONOS_BUILD_JOBS", jobs)
    cores = os.environ.get("NONOS_BUILD_CORES", cores)
    have = os.environ.get("NIX_CONFIG", "")
    return (have + "\n" if have else "") + f"max-jobs = {jobs}\ncores = {cores}"


def sh(*cmd, cwd=None, env=None, capture=False):
    cwd = TREE if cwd is None else cwd
    base = dict(os.environ, NIX_CONFIG=nix_config()) if cmd and cmd[0] == "nix" else dict(os.environ)
    r = subprocess.run(cmd, cwd=cwd, env=dict(base, **(env or {})), text=True,
                       capture_output=capture)
    if r.returncode != 0:
        sys.exit(f"nonos-dev-image: {' '.join(cmd[:3])} failed" + (f":\n{r.stderr}" if capture else ""))
    return r.stdout.strip() if capture else None


def gcroot(name):
    """The link in the copy that roots an output it builds and then reads: a
    host that keeps disk free collects every unrooted store path, mid-build too."""
    return str(TREE / "target/gcroots" / name)


def tree_home():
    """Where the files of the copy live: outside the checkout, one place per
    checkout. Cargo reads every .cargo/config.toml from the directory it runs
    in up to the root and joins their arrays, so a copy inside the checkout
    built with both its own config and the one of the checkout, every rustflag
    twice (`-Z branch-protection` among them, HW-T1-005). Its nix builds take
    the own config of the copy, so the copy keeps it, and lives where no other
    config is above it. The place still ends in target/dev/tree, which is how
    the seal knows a development copy (nonos_seal/dev_market.py)."""
    cache = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache")
    key = hashlib.sha256(str(ROOT.resolve()).encode()).hexdigest()[:16]
    return cache / "nonos-dev-tree" / key / "target/dev/tree"
