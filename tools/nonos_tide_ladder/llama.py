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
"""llama.cpp on the same machine and the same files as the boots of the ladder:
llama-bench pp512 and tg128 for each class member, with the class
memory as a hard cap (`cap`) and the boots' thread count. The llama-bench given is built by the caller at the
commit tools/nix/sources.txt pins, with its best flags for the host; its
JSON names that commit and the CPU, and both go into the table."""

import json
import os
import subprocess
import time

from . import energy
from .cap import capped, scope_works
from .table import MEMORY, ROOT

# Where nonos-qemu keeps the pinned members' files (tools/nonos_qemu/disk.py).
PINNED = os.path.join(ROOT, "target", "models", "files")


def model_path(tier, pinned, set_files, models_dir):
    """The file llama.cpp opens for `tier`: the first part of a split model,
    which names the rest."""
    first = set_files[tier][0][0]
    return os.path.join(PINNED if tier in pinned else models_dir, first)


def command(bench, path, threads, reps):
    """llama-bench pp512 and tg128 on `path`, as JSON."""
    return [bench, "-m", path, "-p", "512", "-n", "128", "-t", str(threads), "-r", str(reps),
            "-o", "json"]


def parse(text):
    """the JSON of llama-bench as (build_commit, cpu, prompt_ts, decode_ts,
    first_token_ms): the first token is the prompt time and one decode
    step, as the gate [TIDE-SPEED] counts it."""
    runs = json.loads(text)
    pp = next(r for r in runs if r["n_prompt"] > 0 and r["n_gen"] == 0)
    tg = next(r for r in runs if r["n_gen"] > 0 and r["n_prompt"] == 0)
    first = (pp["avg_ns"] + tg["avg_ns"] / tg["n_gen"]) / 1e6
    return (pp["build_commit"], pp["cpu_info"], pp["avg_ts"], tg["avg_ts"], round(first))


def run(cls, pinned, set_files, models_dir, bench, threads, reps, out, scope=None):
    """[(class, tier, result or error, cap, watts)] for every member of `cls` but
    its drafts, which propose for the others and are not compared alone, each
    run JSON and stderr kept under OUT/<class>/llama-<tier>.*"""
    name, _, _, members = cls
    scope = scope_works() if scope is None else scope
    os.makedirs(os.path.join(out, name), exist_ok=True)
    found = []
    for tier, role, _ in members:
        if role == "draft":
            continue
        plain = command(bench, model_path(tier, pinned, set_files, models_dir), threads, reps)
        argv, preexec, cap = capped(plain, MEMORY[name], scope)
        print(f"nonos_tide_ladder: llama.cpp {name} {tier} ({cap}): {' '.join(argv)}", flush=True)
        pkgs = energy.packages()
        t0, e0 = time.monotonic(), energy.read(pkgs)
        p = subprocess.run(argv, capture_output=True, text=True, preexec_fn=preexec)
        t1, e1 = time.monotonic(), energy.read(pkgs)
        # The whole run mean power, its loading and warm-up included.
        w = round(energy.joules(pkgs, e0, e1) / (t1 - t0), 1) if e0 and e1 and t1 > t0 else None
        base = os.path.join(out, name, f"llama-{tier}")
        with open(base + ".json", "w") as f:
            f.write(p.stdout)
        with open(base + ".err", "w") as f:
            f.write(p.stderr)
        try:
            found.append((name, tier, parse(p.stdout), cap, w))
        except (ValueError, KeyError, StopIteration):
            found.append((name, tier, f"rc {p.returncode}, see {base}.err", cap, w))
    return found
