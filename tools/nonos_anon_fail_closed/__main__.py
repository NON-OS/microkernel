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

"""Tor fails closed: no caller of net.anon turns Tor being unavailable into a
stream on another network. Reads every Rust source under userland/ and src/,
the host proofs and vendored crates aside, and prints each place a rule
breaks; exits 1 if there is one. `--root` reads another tree."""

import argparse
import os
import sys

from . import nym_rules, rules
from .rust import cut

SKIP_DIRS = {"target", "vendor", ".git", "tests"}


def sources(root):
    for top in ("userland", "src"):
        base = os.path.join(root, top)
        for here, dirs, files in os.walk(base):
            dirs[:] = sorted(d for d in dirs
                             if d not in SKIP_DIRS and not d.endswith("_proofs"))
            for f in sorted(files):
                if f.endswith(".rs"):
                    full = os.path.join(here, f)
                    yield os.path.relpath(full, root).replace(os.sep, "/"), full


def check(path, text, used=None):
    code = cut(text)
    found = []
    found += rules.unavailable_stays_unavailable(code)
    found += rules.tor_arm_stays_tor(code, path, used)
    found += nym_rules.nym_failure_stays_closed(code)
    if path.startswith(rules.ROUTED):
        found += rules.phase_set_in_one_place(code, path)
    found += rules.direct_asked_in_one_place(cut(text, keep_strings=True), path)
    return [(path, line, words) for line, words in found]


def run(root):
    found, read, used = [], 0, set()
    for path, full in sources(root):
        with open(full, encoding="utf-8", errors="replace") as f:
            text = f.read()
        read += 1
        found += check(path, text, used)
    for path, name in sorted(set(rules.LABELS) - used):
        found.append((path, 0, f"fn {name} is listed as a label but no longer has such an arm"))
    return found, read


def main(argv=None):
    here = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--root", default=here)
    args = ap.parse_args(argv)
    found, read = run(args.root)
    for path, line, words in found:
        print(f"{path}:{line}: {words}")
    if found:
        print(f"nonos-anon-fail-closed: {len(found)} place(s) in {read} files", file=sys.stderr)
        return 1
    print(f"nonos-anon-fail-closed: {read} Rust files read; Tor fails closed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
