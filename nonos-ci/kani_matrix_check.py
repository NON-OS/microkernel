#!/usr/bin/env python3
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
"""Every crate with a Kani harness runs in CI, or says why not.

Thirty harnesses sat in crates no verify.yml job named, the constant-time
ones among them, while the project counted them (NKA-2026-035). This reads
every tracked file with a #[kani::proof], finds its crate, and requires the
crate in the proof-crates-kani matrix, or as the working directory of the
kani job, or in EXCLUDED with the finding that holds it out. A crate named
in the matrix with no harness passed its job while checking nothing
(NKA-2026-149), so that fails here too.
"""
import os
import re
import subprocess
import sys

WORKFLOW = ".github/workflows/verify.yml"

# crate directory: why it is not in the matrix yet
EXCLUDED = {
    "userland/shield_core": "NKA-2026-148: one harness runs CBMC out of memory",
    "userland/bt_usb_proofs": "NKA-2026-151: does not build under the pinned Kani",
    "userland/stark_proofs": "does not finish in an hour on one core (NKA-2026-150)",
}


def crate_of(path):
    """The nearest directory above `path` that holds a Cargo.toml."""
    d = os.path.dirname(path)
    while d and not os.path.isfile(os.path.join(d, "Cargo.toml")):
        d = os.path.dirname(d)
    return d


def harness_crates():
    out = subprocess.run(
        ["git", "grep", "-l", "-F", "#[kani::proof]", "--", "*.rs"],
        capture_output=True, text=True,
    ).stdout.split()
    skip = ("userland/vendor/", "third_party/")
    return {crate_of(p) for p in out if not p.startswith(skip)} - {""}


def ci_crates(text):
    """The matrix entries of proof-crates-kani and the directory of the kani job."""
    names = set()
    job = re.search(r"\n  proof-crates-kani:\n(.*?)(?=\n  [a-z][\w-]*:\n|\Z)", text, re.S)
    if job:
        m = re.search(r"\n        crate:\n((?:          (?:- .*|#.*)\n)+)", job.group(1))
        if m:
            names |= set(re.findall(r"^          - (\S+)\s*$", m.group(1), re.M))
    kani = re.search(r"\n  kani:\n(.*?)(?=\n  [a-z][\w-]*:\n|\Z)", text, re.S)
    if kani:
        names |= set(re.findall(r"working-directory: (\S+)", kani.group(1)))
    return names


def main():
    with open(WORKFLOW, encoding="utf-8") as f:
        ci = ci_crates(f.read())
    have = harness_crates()
    missing = sorted(have - ci - set(EXCLUDED))
    stale = sorted(c for c in EXCLUDED if c in ci or c not in have)
    empty = sorted(ci - have)
    for c in missing:
        print("%s has Kani harnesses and no CI job" % c, file=sys.stderr)
    for c in stale:
        print("%s is excluded but is in CI or has no harness" % c, file=sys.stderr)
    for c in empty:
        print("%s is in the Kani CI matrix and has no harness" % c, file=sys.stderr)
    if missing or stale or empty:
        return 1
    print("ok %d harness crates: %d in CI, %d excluded with a reason"
          % (len(have), len(have & ci), len(EXCLUDED)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
