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
"""The capsule STARK policy root, proved once per input set.

    python3 -m tools.zk_root_cache ENROLL ROOT CACHE CAPS:BIN:TRAILER...

The root and the trailers prove each capsule bytes and capabilities, so
the same binaries and capabilities give a root that verifies whoever proves
it. Proving the whole set takes over an hour on the KVM host, which once
ran inside a selftest lane bound and ended it before its guest booted.
So, in order:
  1. ROOT and the trailers already in place and verifying: kept.
  2. CACHE/<key>/ holds them for this input set (key.py: the enroll tool,
     which carries the prover, verifier, STARK parameters and root format,
     the run-time context, then each capsule caps and binary): copied in,
     then verified against the current binaries and caps, which the enroll
     the verify of the tool reads afresh, and kept only if they verify; a cache
     entry is never trusted unchecked.
  3. Otherwise proved, verified, and stored under CACHE/<key>/.
Exit 0 with ROOT in place and verifying; the enroll tool status otherwise."""

import os
import sys

from .key import input_key
from .steps import run


def main(argv=None):
    a = sys.argv[1:] if argv is None else argv
    if len(a) < 4:
        print(__doc__, file=sys.stderr)
        return 2
    enroll, root, cache, specs = a[0], a[1], a[2], a[3:]
    slots = []
    for s in specs:
        caps, bin_, trailer = s.split(":", 2)
        slots.append((caps, bin_, trailer))
    key = input_key(enroll, slots, os.environ)
    return run(enroll, root, os.path.join(cache, key), specs, slots)


if __name__ == "__main__":
    sys.exit(main())
