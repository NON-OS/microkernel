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

"""What the mirror folder must hold, and whether a file holds its pin."""

import glob
import json
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LOCK = "userland/capsule_market/linux-catalogue.sources.lock.json"
IMAGES = "nonos-data/market/images"


@dataclass(frozen=True)
class File:
    name: str      # its name under DIR/linux
    size: int
    pin: str       # the BLAKE3 of a content tar, or the measurement an image's chunk list gives
    kind: str      # "content", "image" or "chunks"
    package: str   # the recipe or image it belongs to
    where: str     # the file of the tree that pins it
    chunk: int = 0  # an image's chunk size


def wanted(root: Path = None) -> list:
    root = root or ROOT
    out = []
    for package, pin in sorted(json.loads((root / LOCK).read_text())["sources"].items()):
        out.append(File(f"{pin['B']}.tar", int(pin["S"]), pin["B"], "content", package, LOCK))
    for path in sorted(glob.glob(str(root / IMAGES / "*.json"))):
        e, rel = json.loads(Path(path).read_text()), str(Path(path).relative_to(root))
        m = e["measurement"]
        out.append(File(f"{m}.image", int(e["image_size"]), m, "image", e["name"], rel, int(e["chunk"])))
        out.append(File(f"{m}.chunks", int(e["list_size"]), m, "chunks", e["name"], rel, int(e["chunk"])))
    return out


def problem(f: File, at: Path, blake3, measurement, chunk_list) -> str:
    """"" when `at` is the pinned file, else why not: a content by its
    BLAKE3, a chunk list by its measurement, an image by the measurement of
    the chunk list its bytes give."""
    if not at.is_file():
        return "missing"
    size = at.stat().st_size
    if size != f.size:
        return f"{size} bytes, pinned {f.size}"
    if f.kind == "content" and blake3(at.read_bytes()) != f.pin:
        return "not the pinned content"
    if f.kind == "chunks" and measurement(at.read_bytes()) != f.pin:
        return "not the pinned chunk list"
    if f.kind == "image" and measurement(chunk_list(at.read_bytes(), f.chunk)) != f.pin:
        return "not the pinned image"
    return ""
