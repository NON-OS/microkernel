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
"""PV3 inputs: the files a scan reads, and the lines of each.

A file named on the command line is always read whole. It is the evidence
the caller asked about, a capture or a serial log, and passing over it
would let a run report PASS on bytes it never read. Only a file found by
walking a directory may be passed over as a large binary, so a scan of a
published tree does not read disk images and archives line by line."""

import os
from pathlib import Path

from .identifying_git import Unreadable

BINARY_LIMIT = 8 << 20


def walk_error(e):
    raise Unreadable(f"{e.filename}: {e.strerror or e}")


def files(paths):
    """(path, named) for each file to scan; named is True for a path given as a file."""
    for root in paths:
        root = Path(root)
        if not root.exists():
            raise Unreadable(f"{root}: no such file or directory")
        if root.is_file():
            yield root, True
            continue
        for d, dirs, names in os.walk(root, onerror=walk_error):
            dirs[:] = sorted(x for x in dirs if x != ".git")
            yield from ((Path(d) / n, False) for n in sorted(names) if not os.path.islink(Path(d) / n))


def scan_file(path, patterns, named):
    """Findings (where, kind, text) in one file, or None for a walked binary over BINARY_LIMIT."""
    try:
        with open(path, "rb") as f:
            if not named and os.fstat(f.fileno()).st_size > BINARY_LIMIT and b"\0" in f.read(8192):
                return None
            f.seek(0)
            return [(f"{path}:{n}", kind, found) for n, raw in enumerate(f, 1)
                    for kind, found in patterns.line(raw.decode("latin-1"))]
    except OSError as e:
        raise Unreadable(f"{path}: {e.strerror or e}") from e
