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
"""One digest for a test tree: SHA-256 over a line per file under its
parts (test262 harness/ and test/; the WASM suite core/), "<sha256 of
the file>  <path>", in path order. Git fetches the pinned commit; this
holds what it fetched to the pin without leaning on the hashes of git."""

import hashlib
from pathlib import Path

PARTS = ("harness", "test")


def digest(root, parts=PARTS):
    root = Path(root)
    h = hashlib.sha256()
    for part in parts:
        for p in sorted((root / part).rglob("*")):
            if p.is_file() and not p.is_symlink():
                rel = p.relative_to(root).as_posix()
                h.update(f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {rel}\n".encode())
    return h.hexdigest()
