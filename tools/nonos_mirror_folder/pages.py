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

"""OUT/pages: exactly what is pushed, one directory for each repository
whose GitHub Pages site serves the mirror (docs/market/mirror-pages.md).

The root site answers at mirror.nonos.software and holds every chunk list
and content tar under linux/, as before. Each chunk of an app image is a
file of its own named by its BLAKE3, and each pinned source by its sha256,
in the site of the name's first hex digit, files-0 to files-f, which Pages
serves under the root's name at /files-<h>/<name>; the installer asks for
a chunk there (capsule_linux install/image/named.rs chunk_path). No file
is over FILE_MAX and no site over SITE_MAX, the limits of a repository's
file and of a Pages site."""

import filecmp
import hashlib
import os
import shutil
import struct
from dataclasses import dataclass
from pathlib import Path

ROOT_SITE = "non-os.github.io"
HOST = "mirror.nonos.software"
SITES = [f"files-{d}" for d in "0123456789abcdef"]
# A repository refuses a file over 100 MB; a Pages site is at most 1 GB.
FILE_MAX = 100_000_000
SITE_MAX = 1_000_000_000
# The head of a chunk list before its one digest a chunk (image_format.py).
LIST_HEAD, DIGEST = 32, 32
# What a site holds beside its files: Pages serves every file as it is.
KEPT = (".nojekyll", "CNAME", ".git")


@dataclass(frozen=True)
class Item:
    site: str
    name: str      # its path in the site
    size: int
    src: Path      # the file its bytes are read from
    at: int        # where in `src` they start
    kind: str      # "list", "content", "chunk" or "source"


def site_of(name: str) -> str:
    """The site a file named by its digest is served from."""
    return f"files-{name[0]}"


def path_of(name: str) -> str:
    """The path a device asks a file named by its digest at."""
    return f"/{site_of(name)}/{name}"


def chunks(listing: bytes) -> tuple:
    """(chunk size, image size, [hex digest]) of a chunk list."""
    size, total = struct.unpack_from("<IQ", listing, 12)
    return size, total, [listing[i:i + DIGEST].hex() for i in range(LIST_HEAD, len(listing), DIGEST)]


def plan(linux: Path, files: list, sources: Path = None) -> tuple:
    """([Item], [line]) for the files of `files` that hold their pins under
    `linux`, and the pinned sources under `sources`: each a file of a site,
    a chunk or a source shared by two only once. A source over FILE_MAX is
    left out with a line saying so; a build fetches it from upstream."""
    items, seen, left = [], set(), []
    for f in files:
        if f.kind in ("chunks", "content"):
            kind = "list" if f.kind == "chunks" else "content"
            items.append(Item(ROOT_SITE, f"linux/{f.name}", f.size, linux / f.name, 0, kind))
            continue
        listing = linux / f"{f.pin}.chunks"
        if not listing.is_file():
            continue
        size, total, rows = chunks(listing.read_bytes())
        for i, name in enumerate(rows):
            if name not in seen:
                seen.add(name)
                items.append(Item(site_of(name), name, min(size, total - i * size), linux / f.name, i * size,
                                  "chunk"))
    for p in sorted(sources.iterdir()) if sources and sources.is_dir() else []:
        if len(p.name) != 64 or p.name in seen or not p.is_file():
            continue
        n = p.stat().st_size
        if n > FILE_MAX:
            left.append(f"sources/{p.name}: {n} bytes, over the {FILE_MAX} a repository takes in a file; "
                        "left out of the pages, a build fetches it from upstream")
            continue
        seen.add(p.name)
        items.append(Item(site_of(p.name), p.name, n, p, 0, "source"))
    return items, left


def over(items: list, file_max: int = FILE_MAX, site_max: int = SITE_MAX) -> list:
    """A line for each file over `file_max` and each site over `site_max`."""
    out = [f"{i.site}/{i.name}: {i.size} bytes, over the {file_max} a repository takes in a file"
           for i in items if i.size > file_max]
    for site in [ROOT_SITE, *SITES]:
        total = sum(i.size for i in items if i.site == site) + (len(cname()) if site == ROOT_SITE else 0)
        if total > site_max:
            out.append(f"{site}: {total} bytes, over the {site_max} a Pages site may be")
    return out


def cname() -> bytes:
    """The root site's CNAME file: the name Pages serves it under."""
    return (HOST + "\n").encode()


def lay(pages: Path, items: list) -> None:
    """Make `pages` exactly the sites of `items`: each file written where it
    is missing or not its bytes, and each file no item names removed. A git
    checkout in a site is kept."""
    for site in [ROOT_SITE, *SITES]:
        d = pages / site
        d.mkdir(parents=True, exist_ok=True)
        (d / ".nojekyll").write_bytes(b"")
        if site == ROOT_SITE:
            (d / "CNAME").write_bytes(cname())
        mine = {i.name: i for i in items if i.site == site}
        for p in sorted(d.rglob("*"), reverse=True):
            rel = p.relative_to(d)
            if rel.parts[0] in KEPT:
                continue
            if p.is_file() and str(rel) not in mine:
                p.unlink()
            elif p.is_dir() and not any(p.iterdir()):
                p.rmdir()
        for name, i in mine.items():
            to = d / name
            if to.is_file() and same(i, to):
                continue
            to.parent.mkdir(parents=True, exist_ok=True)
            write(i, to)


def same(i: Item, at: Path) -> bool:
    """Whether `at` holds the bytes `i` names."""
    if at.stat().st_size != i.size:
        return False
    if i.kind != "chunk":
        return filecmp.cmp(at, i.src, shallow=False)
    with i.src.open("rb") as f:
        f.seek(i.at)
        return f.read(i.size) == at.read_bytes()


def write(i: Item, to: Path) -> None:
    tmp = to.with_name(to.name + ".part")
    if i.kind == "chunk":
        with i.src.open("rb") as f:
            f.seek(i.at)
            tmp.write_bytes(f.read(i.size))
    else:
        try:
            os.link(i.src, tmp)
        except OSError:
            shutil.copyfile(i.src, tmp)
    os.replace(tmp, to)


def problems(pages: Path, items: list, b3) -> list:
    """A line for each file of `items` that `pages` does not hold as it
    should, and each file there no item names, which a push would carry."""
    out = []
    for i in items:
        at = pages / i.site / i.name
        if not at.is_file():
            out.append(f"pages/{i.site}/{i.name}: missing")
        elif at.stat().st_size != i.size:
            out.append(f"pages/{i.site}/{i.name}: {at.stat().st_size} bytes, {i.size} wanted")
        elif i.kind == "chunk" and b3(at.read_bytes()) != i.name:
            out.append(f"pages/{i.site}/{i.name}: not the chunk its name is the BLAKE3 of")
        elif i.kind == "source" and sha256(at) != i.name:
            out.append(f"pages/{i.site}/{i.name}: not the source its name is the sha256 of")
        elif i.kind in ("list", "content") and not filecmp.cmp(at, i.src, shallow=False):
            out.append(f"pages/{i.site}/{i.name}: not the file it is a copy of")
    named = {(i.site, i.name) for i in items}
    for site in [ROOT_SITE, *SITES]:
        d = pages / site
        for p in sorted(d.rglob("*")) if d.is_dir() else []:
            rel = p.relative_to(d)
            if p.is_file() and rel.parts[0] not in KEPT and (site, str(rel)) not in named:
                out.append(f"pages/{site}/{rel}: no pin names it; a push would carry it")
    return out


def sha256(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()
