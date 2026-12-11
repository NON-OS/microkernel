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
"""What a measurement names: the commit it ran at, the sha256 of the image, and
where its log is, so the evidence of a row can be checked by someone else."""

import hashlib
import json
import os
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent


def sha256(path):
    """The sha256 of a file, read in pieces: images are about 1 GB."""
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def commit():
    """The commit the tree is at, with `+dirty` when it has changes."""
    def git(*a):
        return subprocess.run(["git", "-C", str(ROOT), *a], capture_output=True, text=True, check=False)
    head = git("rev-parse", "HEAD").stdout.strip() or "unknown"
    return head + ("+dirty" if git("status", "--porcelain").stdout.strip() else "")


def record(out, row, verdict, **fields):
    """Write `<out>/<row>.json` and print the line the evidence quotes of a row."""
    os.makedirs(out, exist_ok=True)
    body = {"row": row, "verdict": verdict, "commit": commit(), **fields}
    path = os.path.join(out, f"{row.lower()}.json")
    with open(path, "w") as f:
        json.dump(body, f, indent=1, sort_keys=True)
    print(f"[{row.lower()}] {verdict} at {body['commit']}, evidence {path}")
    return path
