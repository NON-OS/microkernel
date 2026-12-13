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
"""The Debian fixes of pcre2 and curl, applied to the unpacked trees: the
pcre2 diff and every patch of the curl series, at -p1. A patch that does
not apply stops the unpack."""

import gzip
import os
import subprocess

from . import pins


def patch(tree, text, what):
    """Apply one patch at -p1 inside TREE; one that does not apply stops."""
    r = subprocess.run(["patch", "-p1", "--forward", "--batch", "--no-backup-if-mismatch",
                        "-s", "-d", tree], input=text, capture_output=True)
    if r.returncode != 0:
        raise SystemExit(f"nonos_r: {what} does not apply: {r.stdout.decode(errors='replace')[-400:]}")


def series(debian):
    """The patches of a Debian series file, in order."""
    with open(os.path.join(debian, "patches", "series"), encoding="utf-8") as f:
        names = [ln.split("#", 1)[0].split() for ln in f]
    return [n[0] for n in names if n]


def apply(part, diff):
    """The pcre2 diff, then the curl series, onto the unpacked trees."""
    with gzip.open(diff, "rb") as f:
        patch(os.path.join(part, pins.ARCHIVES["pcre2"].top), f.read(), "the pcre2 diff")
    debian = os.path.join(part, "debian")
    curl = os.path.join(part, pins.ARCHIVES["curl"].top)
    for name in series(debian):
        with open(os.path.join(debian, "patches", name), "rb") as f:
            patch(curl, f.read(), f"the curl patch {name}")
