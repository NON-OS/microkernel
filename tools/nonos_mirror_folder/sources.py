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

"""The pinned source files of the capsule builds, under OUT/sources/ as
the mirror serves them: each by its sha256, the first place
tools/nonos_source_fetch asks. They are taken from a source cache that
builds filled (NONOS_SRC_CACHE/by-sha256/), each held to the sha256 it is
named by; a file that does not hold is named and left out."""

import hashlib
import os
import re
import shutil
from pathlib import Path

NAME = re.compile(r"^[0-9a-f]{64}$")


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def copied(cache: Path, out: Path) -> tuple:
    """(how many files OUT/sources holds from `cache`, [problem]) after
    copying each one it lacks."""
    src, dest = cache / "by-sha256", out / "sources"
    dest.mkdir(parents=True, exist_ok=True)
    held, bad = 0, []
    for p in sorted(src.iterdir()) if src.is_dir() else []:
        if not NAME.match(p.name) or not p.is_file():
            continue
        got = sha256(p)
        if got != p.name:
            bad.append(f"{p}: sha256 {got}, not the name it is kept under; left out")
            continue
        to = dest / p.name
        if not (to.is_file() and sha256(to) == p.name):
            tmp = to.with_name(p.name + ".part")
            shutil.copyfile(p, tmp)
            os.replace(tmp, to)
        held += 1
    return held, bad
