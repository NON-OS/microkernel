#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The deep fuzz grid of nox/vyper, in chunks that fit a small machine.

The nightly deep profile runs each stateful suite as four slices of 1,250
sequences (seeds 101, 202, 303, 404). The grid runs the same bases as
thirteen chunks of NOX_DEEP=100 each: the chunk c of base B is one pytest
process with --hypothesis-seed=B*100+c, so a base is 1,300 sequences a
suite at least (a suite whose own count is above 100 runs that count).
Each chunk runs under an address-space cap, alone in its process, and its
whole output is kept as DIR/B/SUITE-SEED.log. One line a chunk is appended
to DIR/B/results.tsv: suite, seed, exit code, passing, failing and invalid
test cases (Hypothesis statistics), wall seconds, peak resident kB and the
SHA-256 of the log. A chunk whose last line records exit 0 is not run
again, so a stopped grid resumes where it stopped.

Usage, from nox/vyper with the reference built:
  fuzz_grid.py run DIR BASE... [--suites a,b] [--chunks 0-12] [--jobs 3]
  fuzz_grid.py table DIR [--suites a,b]   the Markdown table of every base
Exit 1 when a chunk fails (run) or a base is incomplete or failing (table).
"""
import argparse
import concurrent.futures
import hashlib
import os
import pathlib
import re
import resource
import subprocess
import sys
import time

SUITES = ["market_invariant", "bond_invariant", "registry", "bond_reward",
          "bond_draw", "ledger_invariant", "differential"]
CHUNKS = 13
DEEP = 100
CAP = 3 << 30
CASES = re.compile(r"(\d+) passing, (\d+) failing, and (\d+) invalid test cases")
FIELDS = 9


def read(base_dir):
    """The last recorded line of each (suite, seed) of one base."""
    rows = {}
    tsv = base_dir / "results.tsv"
    if tsv.exists():
        for line in tsv.read_text().splitlines():
            f = line.split("\t")
            if len(f) == FIELDS:
                rows[(f[0], int(f[1]))] = f
    return rows


def cases(text):
    """Passing, failing and invalid test cases, summed over the log."""
    found = CASES.findall(text)
    return [sum(int(m[i]) for m in found) for i in range(3)]


def chunk(base_dir, suite, seed):
    log = base_dir / f"{suite}-{seed}.log"
    env = dict(os.environ, NOX_DEEP=str(DEEP), NOX_REQUIRE_REFERENCE="1")
    cmd = [sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "-rs",
           f"--hypothesis-seed={seed}", "--hypothesis-show-statistics",
           f"tests/test_{suite}.py"]
    start = time.monotonic()
    with open(log, "wb") as out:
        out.write(f"replay: NOX_DEEP={DEEP} {' '.join(cmd[1:])}\n".encode())
        out.flush()
        proc = subprocess.Popen(
            cmd, env=env, stdout=out, stderr=subprocess.STDOUT,
            preexec_fn=lambda: resource.setrlimit(resource.RLIMIT_AS, (CAP, CAP)))
        _, status, usage = os.wait4(proc.pid, 0)
    proc.returncode = os.waitstatus_to_exitcode(status)
    wall = time.monotonic() - start
    data = log.read_bytes()
    ok, bad, invalid = cases(data.decode(errors="replace"))
    return [suite, str(seed), str(proc.returncode), str(ok), str(bad), str(invalid),
            f"{wall:.0f}", str(usage.ru_maxrss), hashlib.sha256(data).hexdigest()]


def run(args):
    lo, _, hi = args.chunks.partition("-")
    wanted = range(int(lo), int(hi or lo) + 1)
    failed = 0
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        jobs = []
        for base in args.base:
            base_dir = pathlib.Path(args.dir) / str(base)
            base_dir.mkdir(parents=True, exist_ok=True)
            done = read(base_dir)
            for suite in args.suites.split(","):
                for c in wanted:
                    seed = base * 100 + c
                    if done.get((suite, seed), [0, 0, "1"])[2] != "0":
                        jobs.append(pool.submit(chunk, base_dir, suite, seed))
        for job in concurrent.futures.as_completed(jobs):
            row = job.result()
            base_dir = pathlib.Path(args.dir) / str(int(row[1]) // 100)
            with open(base_dir / "results.tsv", "a") as tsv:
                tsv.write("\t".join(row) + "\n")
            print("PASS" if row[2] == "0" else "FAIL", *row[:8], flush=True)
            failed += row[2] != "0"
    return 1 if failed else 0


def table(args):
    bad = 0
    for base_dir in sorted(p for p in pathlib.Path(args.dir).iterdir() if p.is_dir()):
        rows = read(base_dir)
        digest = hashlib.sha256()
        print(f"\n### Base {base_dir.name}\n")
        print("| Suite | Chunks | Pass | Test cases | Invalid | Wall | Peak |")
        print("|---|---|---|---|---|---|---|")
        for suite in SUITES:
            mine = [rows[k] for k in sorted(rows) if k[0] == suite]
            if not mine and suite not in args.suites.split(","):
                continue
            good = [r for r in mine if r[2] == "0" and r[4] == "0"]
            bad += len(good) != CHUNKS
            for r in mine:
                digest.update(bytes.fromhex(r[8]))
            wall = sum(int(r[6]) for r in mine)
            peak = max([int(r[7]) for r in mine], default=0) // 1024
            print(f"| `{suite}` | {len(mine)} | {len(good)} "
                  f"| {sum(int(r[3]) for r in mine):,} | {sum(int(r[5]) for r in mine):,} "
                  f"| {wall // 60} min | {peak} MB |")
        print(f"\nLogs of base {base_dir.name}, SHA-256 over the chunk log hashes in"
              f" table order: `{digest.hexdigest()}`")
    return 1 if bad else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = ap.add_subparsers(dest="mode", required=True)
    r = sub.add_parser("run")
    r.add_argument("dir")
    r.add_argument("base", type=int, nargs="+")
    r.add_argument("--suites", default=",".join(SUITES))
    r.add_argument("--chunks", default=f"0-{CHUNKS - 1}")
    r.add_argument("--jobs", type=int, default=3)
    r.set_defaults(go=run)
    t = sub.add_parser("table")
    t.add_argument("dir")
    t.add_argument("--suites", default=",".join(SUITES))
    t.set_defaults(go=table)
    args = ap.parse_args()
    return args.go(args)


if __name__ == "__main__":
    sys.exit(main())
