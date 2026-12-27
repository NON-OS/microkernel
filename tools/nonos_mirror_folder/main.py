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

from . import make, pins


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


def made(linux: Path, files: list, places: list, cache: Path) -> None:
    """Make each file of `files` that does not hold its pin yet."""
    lacking = checked(linux, files)
    by_recipe = recipes()
    for package in sorted({f.package for f, _ in lacking if f.kind != "content"}):
        if package in make.IMAGES:
            print(f"mirror-folder: building the image of {package}")
            make.image(package, linux, cache / "alpine")
    for f, _ in lacking:
        if f.kind == "content":
            make.content(f, linux, places, by_recipe.get(f.package))


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(prog="nonos-mirror-folder", description=__doc__.splitlines()[0])
    ap.add_argument("--out", required=True, type=Path, help="the folder; its linux/ is what the mirror serves")
    ap.add_argument("--sources", type=Path, help="a folder of <B>.tar contents, as the seal's packages folder")
    ap.add_argument("--cache", type=Path, help="Alpine's packages, kept between runs (default OUT/.cache)")
    ap.add_argument("--check", action="store_true", help="make nothing; hold the folder to the pins")
    ap.add_argument("--only", action="append", default=[], help="this recipe or image alone; repeatable")
    a = ap.parse_args(argv)
    linux = a.out / "linux"
    linux.mkdir(parents=True, exist_ok=True)
    files = [f for f in pins.wanted() if not a.only or f.package in a.only]
    if not a.check:
        sys.path.insert(0, str(pins.ROOT / "tools"))
        from nonos_linux_sources import cache
        source_cache = os.environ.get("NONOS_LINUX_SOURCES_CACHE") or str(cache.where())
        made(linux, files, [a.sources, source_cache], a.cache or a.out / ".cache")
    bad = checked(linux, files)
    for f, why in bad:
        print(f"mirror-folder: linux/{f.name} ({f.package}, pinned in {f.where}): {why}; made by {make.how(f)}")
    for name in stray(linux, pins.wanted()):
        print(f"mirror-folder: linux/{name}: no listing names it; leave it out of the copy")
    print(f"mirror-folder: {len(files) - len(bad)} of {len(files)} files hold their pins in {linux}")
    return 1 if bad else 0
