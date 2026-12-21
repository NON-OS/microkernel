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
"""The CMP-NET run on one machine: each client, C Tor, Arti and the Nym
client, started fresh as many times as asked; its bootstrap timed, then a
number of fetches, each on a fresh circuit for the Tor clients, of a file
whose sha256 is pinned.
Every line, the facts and summary.md go to OUT.

    bash benchmarks/anon-network/fetch_pins.sh PINS
    python3 benchmarks/anon-network/run.py --pins PINS [--reps 5] [--fetches 10] [--seed 0]

The file fetched is the C Tor bundle itself, from its upstream site: a
fixed size, and a pin the fetch script already holds."""

import argparse
import os
import re
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

import clients  # noqa: E402
import facts  # noqa: E402
import nym  # noqa: E402
import summary  # noqa: E402
from fetch import fetch  # noqa: E402


def pin():
    """The URL and sha256 of the file fetched, read from fetch_pins.sh so
    the pin lives in one place."""
    with open(os.path.join(HERE, "fetch_pins.sh")) as f:
        text = f.read()
    name = re.search(r"^tor=(\S+)$", text, re.M)[1]
    sha = re.search(r"^tor_sha=([0-9a-f]{64})$", text, re.M)[1]
    return f"https://dist.torproject.org/torbrowser/16.0.4/{name}", sha


def build_arti(pins, out):
    env = dict(os.environ, CARGO_TARGET_DIR=os.path.join(out, "arti-target"))
    subprocess.run(["cargo", "build", "--release", "--locked", "--manifest-path",
                    os.path.join(pins, "arti-2.9.0", "Cargo.toml")], check=True, env=env)
    return os.path.join(out, "arti-target", "release", "arti")


def one(client, pins, arti, out, rep, a, url, sha, note, exits):
    work = tempfile.mkdtemp(prefix=f"{client}-{rep}-", dir=out)
    first, log = 0.0, os.path.join(out, f"{client}-{rep}.log")
    if client == "nym" and (first := nym.fresh(pins, work, nym.pick(exits, a.seed, rep), log, a.boot_timeout,
                                               note)) is None:
        return
    argv, env = clients.command(client, pins, arti, work)
    p, boot = clients.start(argv, env, clients.READY[client], log, max(a.boot_timeout - first, 1))
    try:
        if boot is None:
            return note(f"NET {client} bootstrap FAIL within {a.boot_timeout} s")
        note(f"NET {client} bootstrap_s={first + boot:.2f}")
        for i in range(a.fetches):
            try:
                user = None if client == "nym" else f"run{rep}-fetch{i}"
                ttfb, n, rate, got = fetch(clients.PORTS[client], url, user)
            except OSError as e:
                note(f"NET {client} fetch FAIL {e}")
                continue
            if got != sha:
                note(f"NET {client} fetch FAIL sha256 {got}")
            else:
                note(f"NET {client} fetch ttfb_ms={ttfb:.1f} mib_s={rate:.3f} bytes={n}")
    finally:
        clients.stop(p)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--pins", required=True)
    ap.add_argument("--clients", default="tor,arti,nym")
    ap.add_argument("--reps", type=int, default=5)
    ap.add_argument("--fetches", type=int, default=10)
    ap.add_argument("--boot-timeout", type=int, default=600, help="seconds a bootstrap may take")
    ap.add_argument("--seed", default="0", help="picks the Nym exit of each repetition")
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "anon-network"))
    a = ap.parse_args()
    out, pins = os.path.abspath(a.out), os.path.abspath(a.pins)
    os.makedirs(out, exist_ok=True)
    url, sha = pin()
    lines, log = [], open(os.path.join(out, "net.log"), "w")

    def note(msg):
        print(msg, flush=True)
        log.write(msg + "\n")
        log.flush()
        lines.append(msg)

    chosen = a.clients.split(",")
    arti = build_arti(pins, out) if "arti" in chosen else None
    exits = nym.directory() if "nym" in chosen else []
    head = facts.head(ROOT, pins, arti, exits, url=url, reps=a.reps, fetches=a.fetches, seed=a.seed)
    for rep in range(a.reps):
        for client in chosen:
            one(client, pins, arti, out, rep, a, url, sha, note, exits)
    with open(os.path.join(out, "summary.md"), "w") as f:
        f.write(f"# CMP-NET run\n\n{head}\n{summary.table(lines)}")
    print(head + "\n" + summary.table(lines))


if __name__ == "__main__":
    main()
