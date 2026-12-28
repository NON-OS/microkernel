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

"""What of a package an image leaves out: the files the NONOS image itself
carries in its Linux tree, which the device refuses to let any package
replace (capsule_linux install/place/check.rs, member/image.rs shadows).
A package holding one of them would fail the whole install there, so the
image is built without that entry and says so by name; the image's own
file stays in its place. The list is the "linux" group of
tools/nix/store.json, as capsule_linux's build/image_files.rs reads it, so
the device and the image agree on it.

A program is kept instead, under BOX at the same path: the Python image's
/usr/bin/python3, its link to python3.14, or the gcc image's /usr/bin/make.
No other package's run meets it there; a run of the image links the path to
it (capsule_linux guest/links_box.rs), so its python3 and make win over the
NONOS image's in its own box. A kept link names its target from the root,
as a relative one would name a path under BOX."""

import io
import json
import posixpath
import tarfile
from pathlib import Path

from nonos_market_catalogue.tarwalk import walk

from .image_split import END, entries

STORE = Path(__file__).resolve().parents[1] / "nix/store.json"
ROOT = "/linux/"
# Where an image keeps its programs the NONOS image carries (links_box.rs).
BOX = "/usr/lib/nonos-box"
# The directories a program is named in, straight in one (links_box.rs BINS).
BINS = ("/bin/", "/sbin/", "/usr/bin/", "/usr/sbin/")


def carried(store: Path = STORE) -> list:
    """The image's own files, each from the root, sorted; ValueError when the
    catalogue holds no "linux" group of paths in /linux."""
    group = json.loads(store.read_text()).get("linux")
    if not isinstance(group, list) or not group:
        raise ValueError(f"{store}: no \"linux\" group")
    files = set()
    for item in group:
        path = item.get("path") if isinstance(item, dict) else None
        if not isinstance(path, str) or not path.startswith(ROOT):
            raise ValueError(f"{store}: {path!r} is not a path in /linux")
        files.add("/" + path[len(ROOT):])
    return sorted(files)


def shadows(at: str, link: bool, image: list) -> bool:
    """member/image.rs: `at` is one of `image`'s files, or, for a link, a
    directory above one."""
    if at in image:
        return True
    under = at.rstrip("/") + "/"
    return link and any(f.startswith(under) for f in image)


def _link_target(entry: bytes) -> str:
    """A hard link's target from the root, `./` cut as the installer cuts it."""
    with tarfile.open(fileobj=io.BytesIO(entry + END)) as t:
        to = t.getmembers()[0].linkname
    while to.startswith("./"):
        to = to[2:]
    return "/" + to.lstrip("/")


def program(at: str) -> bool:
    """links_box.rs: a name straight in one of BINS."""
    return any(at.startswith(b) and len(at) > len(b) and "/" not in at[len(b):] for b in BINS)


def _boxed(entry: bytes, at: str, boxed: dict) -> bytes:
    """`entry` named at BOX + `at`, or where it is with `at` None: a link's
    target from the root, a hard link's at BOX when what it names is kept
    there."""
    with tarfile.open(fileobj=io.BytesIO(entry + END)) as t:
        info = t.getmembers()[0]
        body = t.extractfile(info).read() if info.isfile() else b""
    if at is not None:
        info.name = (BOX + at).lstrip("/")
    if at is not None and info.issym() and not info.linkname.startswith("/"):
        info.linkname = posixpath.normpath(posixpath.join(posixpath.dirname(at), info.linkname))
    if info.islnk():
        to = _link_target(entry)
        info.linkname = boxed.get(to, to).lstrip("/")
    info.size = len(body)
    pad = b"\0" * (-len(body) % 512)
    return info.tobuf(tarfile.PAX_FORMAT, "utf-8", "surrogateescape") + body + pad


def _names_boxed(entry: bytes, boxed: dict) -> bool:
    """Whether `entry` is a hard link to an entry kept under BOX."""
    w = walk(entry + END)
    return len(w) == 1 and w[0].kind == "hardlink" and _link_target(entry) in boxed


def without(name: str, tar: bytes, image: list) -> tuple:
    """`tar` with each entry the device would refuse as `image`'s left out,
    or kept under BOX when it is a program, and the paths left out and
    those kept there. Unchanged, byte for byte, when there are none.
    ValueError when a hard link kept would name an entry left out."""
    kept, gone, boxed = [], [], {}
    for e in entries(tar):
        walked = walk(e + END)
        if len(walked) != 1:
            kept.append(e)
            continue
        w = walked[0]
        at = "/" + w.name.decode("utf-8", "surrogateescape")
        placed = not w.name.startswith(b".") and w.kind != "dir"
        if placed and shadows(at, w.kind == "symlink", image):
            if program(at) and w.kind in ("file", "symlink", "hardlink"):
                boxed[at] = BOX + at
                kept.append((e, at))
            else:
                gone.append(at)
            continue
        kept.append(e)
    if not gone and not boxed:
        return tar, [], []
    out = [_boxed(*e, boxed) if isinstance(e, tuple) else
           _boxed(e, None, boxed) if _names_boxed(e, boxed) else e for e in kept]
    for e in out:
        w = walk(e + END)
        if len(w) == 1 and w[0].kind == "hardlink" and _link_target(e) in gone:
            raise ValueError(f"{name}: a hard link to {_link_target(e)}, which the image carries")
    return b"".join(out) + END, gone, sorted(boxed)
