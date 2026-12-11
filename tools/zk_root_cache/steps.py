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
"""Keep, take from the cache, or prove; each result verified before use."""

import os
import shutil
import subprocess


def _verify(enroll, root, specs):
    if not os.path.isfile(root):
        return False
    r = subprocess.run([enroll, "verify", root, *specs], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return r.returncode == 0


def _copy(pairs):
    for src, dst in pairs:
        os.makedirs(os.path.dirname(dst) or ".", exist_ok=True)
        shutil.copyfile(src, dst)


def _entry(entry, root, slots):
    """(cached file, place) for the root and every trailer."""
    out = [(os.path.join(entry, "root.bin"), root)]
    out += [(os.path.join(entry, "%d.zk_trailer.bin" % i), t) for i, (_, _, t) in enumerate(slots)]
    return out


def run(enroll, root, entry, specs, slots):
    n = len(slots)
    if _verify(enroll, root, specs):
        print("Kept the enrollment of %d capsules: every trailer proves its capsule" % n)
        return 0
    pairs = _entry(entry, root, slots)
    if all(os.path.isfile(c) for c, _ in pairs):
        _copy(pairs)
        if _verify(enroll, root, specs):
            print("Took the enrollment of %d capsules from %s; every trailer verifies" % (n, entry))
            return 0
        print("The cached enrollment at %s does not verify; proving again" % entry)
    print("Enrolling %d capsules under one transparent STARK policy root..." % n, flush=True)
    r = subprocess.run([enroll, "capsules", root, *specs])
    if r.returncode != 0:
        return r.returncode
    if not _verify(enroll, root, specs):
        print("::error::the enrollment just proved does not verify")
        return 1
    os.makedirs(entry, exist_ok=True)
    _copy([(place, cached) for cached, place in pairs])
    return 0
