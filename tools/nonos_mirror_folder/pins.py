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

"""What the mirror folder must hold, and whether a file holds its pin: the
contents the sources lock pins, the images their entries pin, and every
file the committed signed index still sends a device to, so an image a
newer entry replaced stays until the seal signs the new release."""

import glob
import json
import re
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LOCK = "userland/capsule_market/linux-catalogue.sources.lock.json"
IMAGES = "nonos-data/market/images"
INDEX = "nonos-data/market/index.json"
# The chunk of every image (nonos_linux_pack/image_cli.py), and the head of
# a chunk list before its one digest a chunk (image_format.py).
CHUNK = 4 << 20
LIST_HEAD, DIGEST = 32, 32
# The size an image release states in its signed validation note.
STATED = re.compile(r"\b(\d+) bytes\b")


@dataclass(frozen=True)
class File:
    name: str      # its name under DIR/linux
    size: int
    pin: str       # the BLAKE3 of a content tar, or the measurement an image's chunk list gives
    kind: str      # "content", "image" or "chunks"
    package: str   # the recipe or image it belongs to
    where: str     # the file of the tree that pins it
    chunk: int = 0  # an image's chunk size


def pinned(root: Path = None) -> list:
    """What the tree pins today: what a new image or install medium carries."""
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


def wanted(root: Path = None) -> list:
    """What the mirror serves: today's pins and what the signed index still names."""
    now = pinned(root)
    return now + signed(root or ROOT, {f.name for f in now})


def signed(root: Path, pinned: set) -> list:
    """The files of each release of the committed signed index that nothing
    else pins: the image and chunk list of an app image, or a content tar.
    A device still fetches them by that index."""
    out = []
    for e in json.loads((root / INDEX).read_text())["entries"]:
        for r in e.get("releases", []):
            name = r.get("package_url", "").rsplit("/", 1)[-1]
            if not name.endswith((".chunks", ".tar")) or name in pinned:
                continue
            size = STATED.search(r.get("validation", {}).get("note", ""))
            if size is None:
                raise ValueError(f"{INDEX}: {r['release_id']} states no size")
            stated = int(size.group(1))
            package = r["release_id"].split("@")[0].removeprefix("nonos-image-").removeprefix("nonos-")
            if name.endswith(".tar"):
                out.append(File(name, stated, r["package_hash"], "content", package, INDEX))
                continue
            m = name[:-len(".chunks")]
            listed = LIST_HEAD + DIGEST * -(-stated // CHUNK)
            out.append(File(f"{m}.image", stated, m, "image", package, INDEX, CHUNK))
            out.append(File(f"{m}.chunks", listed, m, "chunks", package, INDEX, CHUNK))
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
