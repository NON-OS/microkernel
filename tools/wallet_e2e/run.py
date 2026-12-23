#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The wallet end to end, with one command, one result line per case.

    python3 -I tools/wallet_e2e/run.py            # host tests only
    python3 -I tools/wallet_e2e/run.py --fork URL # and a local mainnet fork

The host tests of the wallet's own code run once per crate (cases.CRATES)
and each case is judged from their results (cases.CASES). With --fork,
anvil is started on 127.0.0.1 as a fork of mainnet read through URL, and
the fork steps run against it: nothing is sent to mainnet, every key is
one of anvil's published development keys, and the node is stopped at the
end. Each line says PASS, FAIL, WAITING (a change not in this tree) or
SKIP (a fork step without anvil), then the case, then what only a started
image shows. The exit status is 1 when any case failed."""

import argparse
import os
import re
import shutil
import signal
import subprocess
import sys
import time
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cases  # noqa: E402

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
LINE = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)", re.M)
PORT = 8545
FORK_BLOCK = "26578595"


def crate_results(directory):
    """Each test of the crate and whether it passed, from one release run."""
    run = subprocess.run(
        ["cargo", "test", "--release", "--", "--test-threads=4"],
        cwd=os.path.join(ROOT, "userland", directory),
        capture_output=True, text=True)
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


def anvil_up(url, port=PORT):
    """anvil on `port` as a fork of mainnet through url, or None without it."""
    anvil = os.environ.get("NOX_ANVIL") or shutil.which("anvil")
    if not anvil:
        return None
    node = subprocess.Popen(
        [anvil, "--port", str(port), "--chain-id", "31337", "--hardfork", "osaka",
         "--fork-url", url, "--fork-block-number", FORK_BLOCK],
        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    body = b'{"jsonrpc":"2.0","id":1,"method":"eth_chainId","params":[]}'
    for _ in range(120):
        try:
            ask = urllib.request.Request(f"http://127.0.0.1:{port}", body,
                                         {"content-type": "application/json"})
            if b"0x7a69" in urllib.request.urlopen(ask, timeout=2).read():
                return node
        except OSError:
            time.sleep(0.5)
    node.send_signal(signal.SIGTERM)
    return None


def fork_step(name):
    """Run one fork step against the node on PORT: True when it held."""
    node = f"http://127.0.0.1:{PORT}"
    if name == "devnet":
        out = os.path.join(os.environ.get("TMPDIR", "/tmp"), "wallet_e2e_devnet")
        cmd = [sys.executable, "-I", "nox/vyper/tools/devnet.py", node, "--out", out]
        env = dict(os.environ)
    else:
        cmd = [sys.executable, "-m", "pytest", "-q", "nox/vyper/tests/test_shield_fork.py"]
        env = dict(os.environ, NOX_SHIELD_NODE=node)
    return subprocess.run(cmd, cwd=ROOT, env=env, capture_output=True).returncode == 0


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--fork", metavar="URL", help="mainnet RPC the fork reads through")
    args = ap.parse_args()
    results = {key: crate_results(d) for key, d in cases.CRATES.items()}
    node = anvil_up(args.fork) if args.fork else None
    steps = {}
    failed = False
    try:
        for case in cases.CASES:
            verdict, why = judge(case, results)
            if verdict == "FAIL" and case.get("needs"):
                verdict, why = "WAITING", case["needs"]
            for step in case.get("fork", []):
                if not args.fork:
                    continue
                if node is None:
                    verdict, why = ("SKIP" if verdict == "PASS" else verdict,
                                    why or "anvil not found or the fork did not start")
                    continue
                if step not in steps:
                    steps[step] = fork_step(step)
                if not steps[step] and verdict == "PASS":
                    verdict, why = "FAIL", f"fork step {step}: {cases.FORK[step]}"
            failed |= verdict == "FAIL"
            tail = f" ({why})" if why else ""
            print(f"{verdict:7} {case['case']}{tail}; image only: {case['image']}")
    finally:
        if node is not None:
            node.send_signal(signal.SIGTERM)
            node.wait()
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
