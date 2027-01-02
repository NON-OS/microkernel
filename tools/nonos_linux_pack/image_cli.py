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

"""`nonos-linux-pack image --package NAME --out DIR`: build an app image
from Alpine with its closure, write `<measurement>.image` and
`<measurement>.chunks` for the package mirror, and print the unsigned
catalogue entry. The same inputs build the same bytes."""

import argparse
import json
import shutil
import tempfile
from pathlib import Path

from nonos_market_catalogue.sources import RELEASE

from . import image_box, image_build, image_closure, image_entry, image_go_std, image_pinned, image_vendor

MIRROR = "https://dl-cdn.alpinelinux.org/alpine"
# 4 MiB: on the mixnet each chunk is one round trip on the kept stream, and a
# broken stream loses at most one chunk.
CHUNK = 4 << 20


def parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(prog="nonos-linux-pack image", description=__doc__)
    p.add_argument("--package", required=True, help="the Alpine package the listing sells")
    p.add_argument("--with", dest="extras", action="append", default=[],
                   help="a package the closure adds that nothing names (as a recipe's `with`)")
    p.add_argument("--out", required=True, type=Path, help="where the image and its list go")
    p.add_argument("--cache", type=Path, help="the fetched packages, kept between runs")
    p.add_argument("--mirror", default=MIRROR, help="Alpine's tree, up to its release directories")
    p.add_argument("--release", default=RELEASE, help="the Alpine release the image is built from, such as v3.25")
    p.add_argument("--package-mirror", default="mirror.nonos.software:80",
                   help="name:port of the NONOS package mirror the device fetches from")
    p.add_argument("--chunk", type=int, default=CHUNK, help="chunk size, a power of two")
    p.add_argument("--mask", default="", help="the box's services, as a recipe's mask (WAYLAND FILES_HOME ...)")
    p.add_argument("--program", default="", help="the program the policy names, a path in the image")
    p.add_argument("--files", type=Path, help="a directory of files the image ships, at the paths they land at")
    p.add_argument("--vendor", metavar="NAME@VERSION=LOCK",
                   help="a Rust program's source and every crate LOCK names, shipped at /usr/src "
                        "(image_vendor.py), beside any --files")
    p.add_argument("--pinned", type=Path, metavar="ENTRY",
                   help="hold the build to this committed entry: only the name-versions it pins go in")
    p.add_argument("--kept", metavar="URL",
                   help="with --pinned, a kept Alpine tree a pinned version is taken from when Alpine "
                        "no longer lists it, its own signed index verified under the same keys")
    p.add_argument("--go-std", action="store_true",
                   help="ship the Go build cache of the standard library the agent reads at "
                        "/usr/lib/go/nonos-std, built by the go of the image (image_go_std.py); "
                        "the build is refused when it comes out empty")
    p.add_argument("--no-gtk-caches", action="store_true",
                   help="leave GTK's caches out; the device then builds them at every launch")
    return p


def shipped_files(a, into: Path, cache: Path):
    """The folder of files the image ships: --files as it is, or with
    --vendor its files and the vendored source laid together in `into`."""
    if not a.vendor:
        return a.files
    crate, sep, lock = a.vendor.partition("=")
    name, at, version = crate.partition("@")
    if not (sep and at and name and version and lock):
        raise ValueError(f"--vendor {a.vendor}: NAME@VERSION=LOCK")
    if a.files:
        shutil.copytree(a.files, into, dirs_exist_ok=True)
    image_vendor.lay(name, version, Path(lock).read_text(), into, cache / "crates")
    return into


def go_std(a, ix, where, cache: Path, files, into: Path) -> Path:
    """The folder of files the image ships, with the cache image_go_std.py
    builds by the go of the closure laid in it; ValueError when the closure
    lacks a package it runs from, or the cache comes out too small to be
    the library."""
    held = {p.name: p for p in image_closure.closure(ix, a.package, tuple(a.extras))}
    lacks = [n for n in image_go_std.NEEDS if n not in held]
    if lacks:
        raise ValueError(f"--go-std: the closure holds no {' and no '.join(lacks)} package")
    if files is not None and Path(files) != into:
        shutil.copytree(files, into, dirs_exist_ok=True)
    tars = [image_build.files((where or {}).get(n, a.mirror), cache, held[n], a.release)
            for n in image_go_std.NEEDS]
    size = image_go_std.lay(tars, into)
    print(f"nonos-linux-pack image: {a.package}: the Go library cache at /{image_go_std.PATH}: {size} bytes")
    return into


def held_index(a, cache: Path) -> tuple:
    """(index, where each package is fetched from, pins): today's whole
    index, or with --pinned only what the committed entry pins, a version
    Alpine no longer lists from the --kept tree, said in one line."""
    if not a.pinned:
        return image_build.index(a.mirror, cache, a.release), None, None
    e = image_pinned.committed(a.pinned, a.package)
    kept = (lambda: image_pinned.texts(a.kept, cache / "kept", a.release)) if a.kept else None
    ix, source, back = image_pinned.pinned(e["packages"], lambda: image_pinned.texts(a.mirror, cache, a.release),
                                           kept)
    if back:
        print(f"nonos-linux-pack image: {a.package}: from the kept Alpine tree {a.kept}: {', '.join(back)}")
    return ix, {n: a.kept if s == "kept" else a.mirror for n, s in source.items()}, e["packages"]


def main(argv) -> int:
    a = parser().parse_args(argv)
    if a.kept and not a.pinned:
        print(f"nonos-linux-pack image: {a.package}: --kept is for a build held to a committed pin (--pinned)")
        return 1
    cache = a.cache or a.out / "cache"
    with tempfile.TemporaryDirectory() as shipped:
        try:
            files = shipped_files(a, Path(shipped), cache)
            ix, where, pins = held_index(a, cache)
            if a.go_std:
                files = go_std(a, ix, where, cache, files, Path(shipped))
            built = image_build.build(ix, a.mirror, cache, a.package, tuple(a.extras), a.chunk,
                                      not a.no_gtk_caches, files, a.program, a.release,
                                      **({"where": where, "pins": pins} if pins else {}))
        except (ValueError, OSError) as why:
            print(f"nonos-linux-pack image: {a.package}: {why}")
            return 1
    try:
        box = image_box.box(built["members"], a.mask, a.program) if a.program else None
    except ValueError as why:
        print(f"nonos-linux-pack image: {a.package}: {why}")
        return 1
    root = built["measurement"].hex()
    a.out.mkdir(parents=True, exist_ok=True)
    (a.out / f"{root}.image").write_bytes(built["image"])
    (a.out / f"{root}.chunks").write_bytes(built["list"])
    entry = image_entry.entry(a.package, built, a.package_mirror, a.chunk)
    if box is not None:
        entry["box"] = box
    (a.out / f"{root}.json").write_text(json.dumps(entry, indent=2) + "\n")
    print(json.dumps(entry, indent=2))
    return 0
