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

"""The run: make what the folder lacks, then hold every file to its pin and
name each that does not hold, with the command that makes it."""

import argparse
import json
import os
import sys
from pathlib import Path

from . import alpine, drift, make, pages, pins, sources


def checked(linux: Path, files: list) -> list:
    """[(File, problem)] for each file that is not its pin under `linux`."""
    sys.path.insert(0, str(pins.ROOT / "tools"))
    from nonos_linux_pack import image_format
    from nonos_market_catalogue.digest import blake3
    out = []
    for f in files:
        why = pins.problem(f, linux / f.name, blake3, lambda b: image_format.measurement(b).hex(),
                           image_format.chunk_list)
        if why:
            out.append((f, why))
    return out


def stray(linux: Path, files: list) -> list:
    """The files under `linux` that no pin names."""
    names = {f.name for f in files}
    return sorted(p.name for p in linux.iterdir() if p.name not in names)


def recipes() -> dict:
    apps = json.loads((pins.ROOT / "userland/capsule_market/linux-catalogue.json").read_text())["apps"]
    return {a["package"]: a for a in apps if isinstance(a, dict) and a.get("kind") == "source"}


def made(linux: Path, files: list, places: list, cache: Path, mirror: str = None, kept: str = None) -> None:
    """Make each file of `files` that does not hold its pin yet."""
    lacking = checked(linux, files)
    by_recipe = recipes()
    # A file only the signed index still names is kept, never built again:
    # its recipe now makes the release that replaced it.
    for package in sorted({f.package for f, _ in lacking if f.kind != "content" and f.where != pins.INDEX}):
        if package in make.IMAGES:
            print(f"mirror-folder: building the image of {package}")
            make.image(package, linux, cache / "alpine" / make.release_of(package), mirror=mirror,
                       **({"kept": kept} if kept else {}))
    for f, _ in lacking:
        if f.kind == "content" and f.where != pins.INDEX:
            make.content(f, linux, places, by_recipe.get(f.package))


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="nonos-mirror-folder", description=__doc__.splitlines()[0])
    ap.add_argument("--out", required=True, type=Path,
                    help="the folder: linux/ holds the files, pages/ the sites to push (docs/market/mirror-pages.md)")
    ap.add_argument("--sources", type=Path, help="a folder of <B>.tar contents, as the seal's packages folder")
    ap.add_argument("--cache", type=Path, help="Alpine's packages, kept between runs (default OUT/.cache)")
    ap.add_argument("--check", action="store_true", help="make nothing; hold the folder to the pins")
    ap.add_argument("--only", action="append", default=[], help="this recipe or image alone; repeatable")
    ap.add_argument("--keep-alpine", action="store_true",
                    help="also keep every Alpine package the images are built from, under OUT/alpine")
    ap.add_argument("--alpine-mirror", help="Alpine's tree to build the images from, such as file://OUT/alpine")
    ap.add_argument("--drift", action="store_true",
                    help="make nothing; compare every package an image entry pins with Alpine's signed "
                         "index of today and name each that drifted")
    ap.add_argument("--kept-alpine", metavar="URL",
                    help="a kept Alpine tree (such as one --keep-alpine laid) an image held to its committed "
                         "pin takes a version from when Alpine no longer lists it")
    ap.add_argument("--source-cache", type=Path,
                    help="a source cache builds filled (NONOS_SRC_CACHE): its files go to OUT/sources")
    a = ap.parse_args(argv)
    # Absolute before any use: an image is built with tools/ as its working
    # directory (make.py), where a relative cache named a folder in the tree.
    a.out = a.out.resolve()
    a.cache = a.cache.resolve() if a.cache else None
    if a.drift:
        lines, ok = drift.report(pins.ROOT, (a.cache or a.out / ".cache") / "drift",
                                 a.alpine_mirror or drift.MIRROR)
        for line in lines:
            print(f"mirror-folder: {line}")
        return 0 if ok else 1
    linux = a.out / "linux"
    linux.mkdir(parents=True, exist_ok=True)
    # A replaced file is not made here, so a build of `--only` packages asks for today's alone.
    files = pins.pinned() if a.only and not a.check else pins.wanted()
    files = [f for f in files if not a.only or f.package in a.only]
    if not a.check:
        sys.path.insert(0, str(pins.ROOT / "tools"))
        from nonos_linux_sources import cache
        source_cache = os.environ.get("NONOS_LINUX_SOURCES_CACHE") or str(cache.where())
        made(linux, files, [a.sources, source_cache], a.cache or a.out / ".cache", a.alpine_mirror, a.kept_alpine)
    bad = checked(linux, files)
    gone = kept_alpine(a, [f.package for f in files if f.kind != "content"]) if a.keep_alpine else []
    for f, why in bad:
        made_by = make.how(f) if f.where == pins.INDEX else f"made by {make.how(f)}"
        print(f"mirror-folder: linux/{f.name} ({f.package}, pinned in {f.where}): {why}; {made_by}")
    for name in stray(linux, pins.wanted()):
        print(f"mirror-folder: linux/{name}: no listing names it; leave it out of the copy")
    print(f"mirror-folder: {len(files) - len(bad)} of {len(files)} files hold their pins in {linux}")
    for name, why in gone:
        print(f"mirror-folder: alpine {name}: {why}")
    rotten = []
    if a.source_cache and not a.check:
        held, rotten = sources.copied(a.source_cache, a.out)
        for why in rotten:
            print(f"mirror-folder: {why}")
        print(f"mirror-folder: {held} pinned source files in {a.out / 'sources'}")
    refused = paged(a, linux, files, bad)
    return 1 if bad or gone or rotten or refused else 0


def paged(a, linux: Path, files: list, bad: list) -> list:
    """Lay OUT/pages from the files that hold their pins (unless --check),
    then hold it to them and to the limits of a repository and a site; a
    line for each that does not hold. A run of `--only` packages leaves it,
    which every pin makes."""
    if a.only:
        print("mirror-folder: pages/ left as it is: a run with --only makes part of the mirror")
        return []
    sys.path.insert(0, str(pins.ROOT / "tools"))
    from nonos_market_catalogue.digest import blake3
    held = [f for f in files if f not in {g for g, _ in bad}]
    items, left = pages.plan(linux, held, a.out / "sources")
    for why in left:
        print(f"mirror-folder: {why}")
    refused = pages.over(items)
    if not refused and not a.check:
        pages.lay(a.out / "pages", items)
    if not refused:
        refused = pages.problems(a.out / "pages", items, lambda b: blake3(b))
    for why in refused:
        print(f"mirror-folder: {why}")
    sites = len(pages.SITES) + 1
    print(f"mirror-folder: {len(items)} files in the {sites} sites of {a.out / 'pages'}"
          + ("" if refused else ", each within a repository's file and a site's size; push them as "
             "docs/market/mirror-pages.md says"))
    return refused


def kept_alpine(a, images: list) -> list:
    """Keep (unless --check) and hold to their signed index the Alpine
    packages of `images`, each release in its own tree; [(name, why)] for
    each that does not hold."""
    sys.path.insert(0, str(pins.ROOT / "tools"))
    from nonos_linux_pack import image_build
    entries = [json.loads(p.read_text()) for p in sorted((pins.ROOT / pins.IMAGES).glob("*.json"))]
    found, count = [], 0
    for release in sorted({make.release_of(n) for n in images if n in make.IMAGES}):
        names = [n for n in images if n in make.IMAGES and make.release_of(n) == release]
        wanted = sorted({p for e in entries if e["name"] in names for p in e["packages"]})
        count += len(wanted)
        if not a.check:
            cache = (a.cache or a.out / ".cache") / "alpine" / release
            mirror = a.alpine_mirror or "https://dl-cdn.alpinelinux.org/alpine"
            for name in alpine.fill(cache, wanted, mirror, image_build.index, image_build.files, release):
                print(f"mirror-folder: alpine {release} {name}: no longer in the index of {mirror}")
            alpine.kept(cache, a.out, wanted, release)
        found += alpine.problems(a.out, wanted, image_build.index, image_build.files, release)
    print(f"mirror-folder: {count - len(found)} of {count} Alpine packages kept as their signed "
          f"index pins them in {alpine.tree(a.out)}")
    return found
