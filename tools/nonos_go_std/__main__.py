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
"""go-std: the choice of packages, their batches, and one batch.

  select LISTING [--hand FILE]   the chosen packages, one a line; with
                                 --skips OUT, the left out, "PATH WHY"
  plan CHOSEN --fits CMD --out BATCHES --skips SKIPS
                                 batches of the chosen packages; CMD with
                                 the packages as arguments prints why they
                                 do not fit, and nothing when they do
  batch BATCHES K                the packages of batch K, one a line
  count BATCHES                  the number of batches
  steps STEPS BATCHES SETTING    the steps of one boot that runs the
                                 batches SETTING names (3, 5-10, 5,6,7)
                                 after the setup of STEPS (go-std.steps)
"""

import argparse
import subprocess
import sys

from . import batches, select, steps


def run_select(a):
    with open(a.listing, encoding="utf-8") as f:
        pkgs = select.listing(f.read())
    hand = {}
    if a.hand:
        with open(a.hand, encoding="utf-8") as f:
            hand = select.by_hand(f.read())
    chosen, left = select.choose(pkgs, hand)
    print("\n".join(chosen))
    if a.skips:
        with open(a.skips, "w", encoding="utf-8") as f:
            f.write("".join(f"{p} {why}\n" for p, why in left))
    return 0


def run_plan(a):
    with open(a.chosen, encoding="utf-8") as f:
        paths = [line.strip() for line in f if line.strip()]

    def fits(pkgs):
        r = subprocess.run(a.fits.split() + pkgs, capture_output=True, text=True)
        why = r.stdout.strip().splitlines()
        if r.returncode == 0:
            return None
        return why[-1] if why else f"the fit check ended {r.returncode}"

    got, left = batches.plan(paths, fits)
    with open(a.out, "w", encoding="utf-8") as f:
        f.write(batches.write(got))
    with open(a.skips, "a", encoding="utf-8") as f:
        f.write("".join(f"{p} does not build into go-std: {why}\n" for p, why in left))
    print(f"nonos_go_std: {sum(map(len, got))} packages in {len(got)} batches, {len(left)} left out")
    return 0


def run_batch(a):
    with open(a.batches, encoding="utf-8") as f:
        got = batches.read(f.read())
    if not 1 <= a.k <= len(got):
        print(f"nonos_go_std: batch {a.k} is not one of 1 to {len(got)}", file=sys.stderr)
        return 2
    print("\n".join(got[a.k - 1]))
    return 0


def run_count(a):
    with open(a.batches, encoding="utf-8") as f:
        print(len(batches.read(f.read())))
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_go_std", description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("select")
    s.add_argument("listing")
    s.add_argument("--hand")
    s.add_argument("--skips")
    s.set_defaults(fn=run_select)
    p = sub.add_parser("plan")
    p.add_argument("chosen")
    p.add_argument("--fits", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--skips", required=True)
    p.set_defaults(fn=run_plan)
    b = sub.add_parser("batch")
    b.add_argument("batches")
    b.add_argument("k", type=int)
    b.set_defaults(fn=run_batch)
    c = sub.add_parser("count")
    c.add_argument("batches")
    c.set_defaults(fn=run_count)
    t = sub.add_parser("steps")
    t.add_argument("steps")
    t.add_argument("batches")
    t.add_argument("setting")
    t.set_defaults(fn=steps.run)
    a = ap.parse_args(argv)
    return a.fn(a)


if __name__ == "__main__":
    sys.exit(main())
