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
"""Decoder speed before and after: export two commits with git archive,
copy speed.rs into the capsule_browser_proofs tests of each, build both in
release, and run them in turns, round after round, on one directory of
inputs taken from the second commit, so both decode the same bytes; each
round swaps which side runs first. Prints
a table of the median per case, before, after and the change.

    python3 benchmarks/decoders/run.py --before REV --after REV [--rounds 3]
"""

import argparse
import os
import shutil
import statistics
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CRATE = "userland/capsule_browser_proofs"
TEST = "zz_decoder_speed"
INPUTS = (
    "screenshots/desktop.png",
    "assets/banner.png",
    "nonos-bootloader/assets/art/source/setup.jpg",
    "userland/capsule_browser_proofs/fixtures/img/lossy.webp",
    "userland/capsule_browser_proofs/fixtures/img/lossless.webp",
    "docs/media/diagram-boot-steps.svg",
    "userland/capsule_market/logos/nnn.svg",
    "userland/toolkit/assets/fonts/NotoSans-Regular.ttf",
    "userland/capsule_browser_proofs/fixtures/fonts/JetBrainsMono-Regular.woff2",
)


def parse(output):
    """{case: ns} of the SPEED lines in a run's output. libtest may print
    `test ... ` before the first one on the same line."""
    got = {}
    for line in output.splitlines():
        at = line.find("SPEED ")
        if at < 0:
            continue
        fields = line[at:].split()
        if len(fields) == 3 and fields[2].isdigit():
            got[fields[1]] = int(fields[2])
    return got


def table(before, after):
    """The lines of the table from {case: [ns per round]} of each side, in
    the order the cases first ran; a case one side lacks is named."""
    lines = [f"| Case | Before | After | Change |", "|---|---|---|---|"]
    for case in dict.fromkeys(list(before) + list(after)):
        if case not in before or case not in after:
            lines.append(f"| {case} | {'-' if case not in before else ''} | {'-' if case not in after else ''} | one side only |")
            continue
        b, a = statistics.median(before[case]), statistics.median(after[case])
        lines.append(f"| {case} | {b / 1e6:.3f} ms | {a / 1e6:.3f} ms | {100 * (a - b) / b:+.1f}% |")
    return lines


def order(round_index):
    """The sides in the order round `round_index` runs them: each round
    swaps which goes first, as the second run of a round was measured
    slower on a shared machine whatever it ran."""
    return ("before", "after") if round_index % 2 == 0 else ("after", "before")


def export(rev, dest):
    dest.mkdir(parents=True)
    tar = subprocess.run(["git", "-C", str(ROOT), "archive", "--format=tar", rev],
                         check=True, capture_output=True).stdout
    subprocess.run(["tar", "-x", "-C", str(dest)], input=tar, check=True)


def build(tree, target):
    shutil.copy2(Path(__file__).with_name("speed.rs"), tree / CRATE / "tests" / f"{TEST}.rs")
    out = subprocess.run(["cargo", "test", "--locked", "--release", "--test", TEST, "--no-run",
                          "--message-format=json"], cwd=tree / CRATE, capture_output=True, text=True,
                         env=dict(os.environ, CARGO_TARGET_DIR=str(target)))
    if out.returncode:
        sys.exit(f"decoders: {tree.name} did not build:\n{out.stderr[-4000:]}")
    for line in out.stdout.splitlines():
        if '"executable":"' in line and TEST in line:
            return line.split('"executable":"')[1].split('"')[0]
    sys.exit(f"decoders: no test binary for {tree.name}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--before", required=True)
    ap.add_argument("--after", default="HEAD")
    ap.add_argument("--rounds", type=int, default=3)
    ap.add_argument("--work", type=Path, default=ROOT / "target" / "decoder-speed")
    a = ap.parse_args()
    if a.work.exists():
        shutil.rmtree(a.work)
    sides = {"before": a.before, "after": a.after}
    bins = {}
    for side, rev in sides.items():
        export(rev, a.work / side)
        bins[side] = build(a.work / side, a.work / f"target-{side}")
    inputs = a.work / "inputs"
    for name in INPUTS:
        (inputs / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(a.work / "after" / name, inputs / name)
    runs = {side: {} for side in sides}
    env = dict(os.environ, DECODER_SPEED_INPUTS=str(inputs))
    for r in range(a.rounds):
        for side in order(r):
            out = subprocess.run([bins[side], "--nocapture", "--test-threads", "1"],
                                 capture_output=True, text=True, env=env)
            if out.returncode:
                sys.exit(f"decoders: the {side} run failed:\n{out.stdout[-2000:]}{out.stderr[-2000:]}")
            for case, ns in parse(out.stdout).items():
                runs[side].setdefault(case, []).append(ns)
    print(f"decoders: before {a.before}, after {a.after}, {a.rounds} rounds")
    print("\n".join(table(runs["before"], runs["after"])))


if __name__ == "__main__":
    main()
