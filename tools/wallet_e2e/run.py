#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The wallet end to end, with one command, one result line per case.

    python3 -I tools/wallet_e2e/run.py              # host tests only
    python3 -I tools/wallet_e2e/run.py --fork URL   # and a local mainnet fork
    python3 -I tools/wallet_e2e/run.py --dry-run    # print each step, run none

The host tests of the wallet's own code run once per crate (cases.CRATES)
and each case is judged from their results (cases.CASES). With --fork,
anvil is started on 127.0.0.1 as a fork of mainnet read through URL, and
the fork steps run against it: nothing is sent to mainnet, every key is
one of anvil's published development keys, and the node is stopped at the
end. Each line says PASS, FAIL, WAITING (a change not in this tree) or
SKIP (a fork step without a fork, with the reason), then the case, then
what only a started image shows. The exit status is 1 when any case
failed."""

import argparse
import os
import re
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cases  # noqa: E402
import fork  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
LINE = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)", re.M)
PORT = 8545
STEP_S = 1800


def crate_command(directory):
    return ["cargo", "test", "--release", "--", "--test-threads=4"], \
        os.path.join(ROOT, "userland", directory)


def crate_results(directory):
    """Each test of the crate and whether it passed, from one release run."""
    cmd, cwd = crate_command(directory)
    run = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    return {name: state == "ok" for name, state in LINE.findall(run.stdout)}


def judge(case, results):
    """PASS or FAIL for the host part of a case, and why when it failed."""
    for crate, part in case["tests"]:
        named = [ok for name, ok in results[crate].items() if part in name]
        if not named:
            return "FAIL", f"no test in {cases.CRATES[crate]} matches {part}"
        if not all(named):
            return "FAIL", f"a test in {cases.CRATES[crate]} matching {part} failed"
    return "PASS", ""


def step_command(name, port=PORT):
    """The command of a fork step and its environment, for the node on port."""
    node = fork.local(port)
    fork.refuse_unless_local(node)
    if name == "devnet":
        out = os.path.join(os.environ.get("TMPDIR", "/tmp"), "wallet_e2e_devnet")
        return [sys.executable, "-I", "nox/vyper/tools/devnet.py", node, "--out", out], \
            dict(os.environ)
    return [sys.executable, "-m", "pytest", "-q", "nox/vyper/tests/test_shield_fork.py"], \
        dict(os.environ, NOX_SHIELD_NODE=node)


def fork_step(name, port=PORT, limit_s=STEP_S):
    """Run one fork step against the node on port: (held, why)."""
    cmd, env = step_command(name, port)
    try:
        done = subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True, timeout=limit_s)
    except subprocess.TimeoutExpired:
        return False, f"fork step {name} took over {limit_s} s"
    except OSError as e:
        return False, f"fork step {name} did not start ({e.__class__.__name__})"
    if done.returncode != 0:
        return False, f"fork step {name}: {cases.FORK[name]}"
    return True, ""


def lines(results, forked, node_why, step):
    """One line per case. `forked`: --fork was given; `node_why`: why there
    is no node, or None when it runs; `step(name)`: (held, why), once each."""
    seen, out = {}, []
    for case in cases.CASES:
        verdict, why = judge(case, results)
        if verdict == "FAIL" and case.get("needs"):
            verdict, why = "WAITING", case["needs"]
        for name in case.get("fork", []) if forked else []:
            if node_why is not None:
                if verdict == "PASS":
                    verdict, why = "SKIP", node_why
                continue
            if name not in seen:
                seen[name] = step(name)
            held, said = seen[name]
            if not held and verdict == "PASS":
                verdict, why = "FAIL", said
        tail = f" ({why})" if why else ""
        out.append((verdict, f"{verdict:7} {case['case']}{tail}; image only: {case['image']}"))
    return out


def dry_run(forked):
    """Each step the run would take, in order; nothing is run."""
    for key, directory in cases.CRATES.items():
        cmd, cwd = crate_command(directory)
        print(f"test    {' '.join(cmd)}  (in {os.path.relpath(cwd, ROOT)})")
    if forked:
        print(f"node    anvil on {fork.local(PORT)}, chain 31337, fork block {fork.FORK_BLOCK}")
    for case in cases.CASES:
        names = ", ".join(f"{cases.CRATES[c]}:{p}" for c, p in case["tests"])
        steps = ", ".join(case.get("fork", [])) if forked else ""
        print(f"case    {case['case']}: {names}" + (f"; fork: {steps}" if steps else ""))


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--fork", metavar="URL", help="mainnet RPC the fork reads through")
    ap.add_argument("--dry-run", action="store_true", help="print each step, run none")
    args = ap.parse_args(argv)
    if args.dry_run:
        dry_run(bool(args.fork))
        return 0
    results = {key: crate_results(d) for key, d in cases.CRATES.items()}
    node, why = fork.anvil_up(args.fork, PORT) if args.fork else (None, None)
    try:
        out = lines(results, bool(args.fork), why, fork_step)
    finally:
        fork.stop(node)
    for _, line in out:
        print(line)
    return 1 if any(v == "FAIL" for v, _ in out) else 0


if __name__ == "__main__":
    sys.exit(main())
