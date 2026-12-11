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
import argparse
import os
import subprocess
import sys

from nonos_qwen_tier.pins import pins

from .plan import argv, missing
from . import compare, energy, fit, llama, prov
from .copies import copy_table
from .draft import draft_table
from .memo import memo_table
from .train import train_table
from .speed import SPEED, speed_table
from .summary import table, twice
from .table import MEMORY, ROOT, classes, files


def boot(name, args, serial):
    """One boot of a class: the launcher rc and the text of the serial log."""
    print(f"nonos_tide_ladder: class {name}: nix run .#qemu -- {' '.join(args)}", flush=True)
    watch = energy.Watch(serial, energy.packages())
    watch.start()
    rc = subprocess.call(["nix", "run", ".#qemu", "--", *args], cwd=ROOT)
    watch.stop()
    energy.keep(serial + ".watts.json", energy.per_run(watch, SPEED))
    text = open(serial, errors="replace").read() if os.path.exists(serial) else ""
    return rc, text


def main():
    ap = argparse.ArgumentParser(prog="nonos_tide_ladder")
    ap.add_argument("--image", required=True, help="the dev image, built with --tide (the gate)")
    ap.add_argument("--models", required=True, help="the unpinned members' files, by model-set name")
    ap.add_argument("--class", dest="only", action="append", default=[], help="a class (default all)")
    ap.add_argument("--out", default="target/tide-ladder")
    ap.add_argument("--smp", type=int, default=8)
    ap.add_argument("--timeout", type=int, default=21600)
    ap.add_argument("--twice", action="store_true",
                    help="boot each class a second time and compare its records (Bd)")
    ap.add_argument("--llama-bench", help="llama.cpp's llama-bench, built best for this host: "
                    "run on the same files, memory and threads, beside the boots (compare.md)")
    ap.add_argument("--reps", type=int, default=3, help="llama-bench's repetitions")
    ap.add_argument("--no-boot", action="store_true",
                    help="with --llama-bench, compare against the serial logs already in --out")
    ap.add_argument("--fit", help="B7: a tide-fitted-<digest> file; boots 32g-fit (fit.md), "
                    "and only it unless --class names classes too")
    a = ap.parse_args()
    if a.no_boot and not a.llama_bench:
        ap.error("--no-boot needs --llama-bench")
    a.image, a.models, a.out = (os.path.abspath(p) for p in (a.image, a.models, a.out))
    every = [] if a.fit and not a.only else classes()
    ladder = [c for c in every if not a.only or c[0] in a.only]
    if a.only and len(ladder) != len(set(a.only)):
        sys.exit(f"nonos_tide_ladder: classes are {' '.join(c[0] for c in classes())}")
    pinned, set_files = set(pins()), files()
    needed = (p for c in ladder for p in missing(c[3], pinned, set_files, a.models))
    lacking = list(dict.fromkeys(needed))
    if lacking:
        sys.exit("nonos_tide_ladder: missing or of the wrong length:\n  " + "\n  ".join(lacking))
    if a.llama_bench:
        a.llama_bench = os.path.abspath(a.llama_bench)
    if a.no_boot:
        return against_llama(a, ladder, pinned, set_files)
    if a.fit:
        print(fit.run(a, pinned, set_files, boot), end="")
        if not a.only:
            return None
    results, same = [], []
    for c in ladder:
        out = os.path.join(a.out, c[0])
        os.makedirs(out, exist_ok=True)
        serial = os.path.join(out, "serial.log")
        args = argv(c, pinned, set_files, a.models, a.image, serial, a.smp, a.timeout)
        rc, text = boot(c[0], args, serial)
        results.append((c[0], MEMORY[c[0]], rc, text))
        if a.twice:
            again = os.path.join(out, "serial-2.log")
            args2 = argv(c, pinned, set_files, a.models, a.image, again, a.smp, a.timeout)
            _, text2 = boot(c[0], args2, again)
            same.append((c[0], *twice(text, text2)))
    tables = [table(results), speed_table(results), draft_table(results), copy_table(results),
              memo_table(results), train_table(results)]
    summary = "\n".join(x for x in tables if x) + "".join(
        f"\nBd class {n}: {k} of {of} records identical on two machines\n" for n, k, of in same)
    with open(os.path.join(a.out, "summary.md"), "w") as f:
        f.write(prov.here(ROOT, sys.argv[1:]) + summary)
    print(summary, end="")
    if a.llama_bench:
        against_llama(a, ladder, pinned, set_files)


def against_llama(a, ladder, pinned, set_files):
    """llama-bench on every member of the ladder, then compare.md: the
    serial logs under --out set beside it."""
    found = [r for c in ladder for r in llama.run(c, pinned, set_files, a.models,
                                                  a.llama_bench, a.smp, a.reps, a.out)]
    serials, watts = {}, {}
    for c in ladder:
        path = os.path.join(a.out, c[0], "serial.log")
        serials[c[0]] = open(path, errors="replace").read() if os.path.exists(path) else ""
        watts.update(energy.kept(path + ".watts.json"))
    text = compare.table(serials, found, watts)
    with open(os.path.join(a.out, "compare.md"), "w") as f:
        f.write(prov.here(ROOT, sys.argv[1:]) + text)
    print(text, end="")


if __name__ == "__main__":
    main()
