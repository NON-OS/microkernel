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
"""The llama.cpp side of R4 in a Linux KVM guest (guest.py): one boot of the
guest built by `nix build .#llama-guest` on the parts of the 70B, at R4 memory
and the given vCPUs; r4-llama-guest.md under --out sets it beside the NONOS
The serial log of R4 boot when one is there."""

import argparse
import os
import sys

from nonos_qwen_tier.pins import pins

from . import batched, compare, guest, prov, r4
from .llama import PINNED
from .plan import missing
from .table import ROOT, files, memory


def main():
    ap = argparse.ArgumentParser(prog="nonos-llama-guest")
    ap.add_argument("--guest", required=True, help="the output of nix build .#llama-guest")
    ap.add_argument("--models", required=True, help="the unpinned members' files, by model-set name")
    ap.add_argument("--out", default="target/tide-ladder")
    ap.add_argument("--smp", type=int, default=8, help="vCPUs and threads, as the NONOS boot's")
    ap.add_argument("--reps", type=int, default=3, help="llama-bench's repetitions")
    ap.add_argument("--timeout", type=int, default=21600)
    a = ap.parse_args()
    a.guest, a.models, a.out = (os.path.abspath(p) for p in (a.guest, a.models, a.out))
    pinned, set_files = set(pins()), files()
    lacking = list(missing(r4.CLASS[3], pinned, set_files, a.models))
    if lacking:
        sys.exit("nonos-llama-guest: missing or of the wrong length:\n  " + "\n  ".join(lacking))
    tier = r4.PLANNER[0]
    where = PINNED if tier in pinned else a.models
    parts = [os.path.join(where, f) for f, _ in set_files[tier]]
    bench, many = guest.run(r4.CLASS, memory(r4.NAME), parts, a.guest, a.smp, a.reps, a.out,
                            a.timeout)
    path = os.path.join(a.out, r4.NAME, "serial.log")
    serials = {r4.NAME: open(path, errors="replace").read() if os.path.exists(path) else ""}
    text = compare.table(serials, bench) + "\n" + batched.table(serials, many)
    with open(os.path.join(a.out, "r4-llama-guest.md"), "w") as f:
        f.write(prov.here(ROOT, sys.argv[1:], ("python3", "tools/nonos-llama-guest.py")) + text)
    print(text, end="")


if __name__ == "__main__":
    main()
