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

"""The Alpine packages the app images are built from, kept beside them:
both signed indexes and every .apk an image entry names, laid out as
Alpine's tree is (<release>/<branch>/x86_64/, one release per image), so `--alpine-mirror
file://DIR/alpine` builds the same images after Alpine's CDN has dropped
those versions. Each kept .apk is held to the size and checksum the kept
signed index gives it, as the image build holds a fetched one."""

import glob
import json
import shutil
from pathlib import Path

from .pins import IMAGES, ROOT

RELEASE, ARCH, BRANCHES = "v3.20", "x86_64", ("main", "community")


def packages(root: Path = None) -> list:
    """Every name-version an image entry names, once, sorted."""
    root = root or ROOT
    names = set()
    for path in glob.glob(str(root / IMAGES / "*.json")):
        names.update(json.loads(Path(path).read_text())["packages"])
    return sorted(names)


def tree(out: Path) -> Path:
    return out / "alpine"


def fill(cache: Path, wanted: list, mirror: str, index, files, release: str = RELEASE) -> list:
    """Fetch into the image build's cache each wanted .apk it lacks, from
    `mirror`, held to the signed index as the build holds it; the
    name-versions the mirror's index no longer has."""
    lacking = [n for n in wanted if not any((cache / b / f"{n}.apk").is_file() for b in BRANCHES)]
    if not lacking:
        return []
    ix = index(mirror, cache, release)
    found = {f"{p.name}-{p.version}": p for p in ix.pkgs}
    for name in lacking:
        if name in found:
            files(mirror, cache, found[name], release)
    return [n for n in lacking if n not in found]


def kept(cache: Path, out: Path, wanted: list, release: str = RELEASE) -> list:
    """Copy the indexes and each wanted .apk from the image build's cache
    into the kept tree; the name-versions the cache does not hold."""
    top = tree(out) / release
    for branch in BRANCHES:
        index = cache / f"{branch}-APKINDEX.tar.gz"
        if index.is_file():
            (top / branch / ARCH).mkdir(parents=True, exist_ok=True)
            shutil.copyfile(index, top / branch / ARCH / "APKINDEX.tar.gz")
    lacking = []
    for name in wanted:
        found = [b for b in BRANCHES if (cache / b / f"{name}.apk").is_file()]
        if not found:
            lacking.append(name)
            continue
        (top / found[0] / ARCH).mkdir(parents=True, exist_ok=True)
        shutil.copyfile(cache / found[0] / f"{name}.apk", top / found[0] / ARCH / f"{name}.apk")
    return lacking


def problems(out: Path, wanted: list, index, files, release: str = RELEASE) -> list:
    """[(name, why)] for each wanted package the kept tree does not hold as
    its signed index pins it. `index(mirror, cache)` reads the kept signed
    indexes; `files(mirror, cache, pkg)` holds one .apk to them, raising
    ValueError (nonos_linux_pack image_build)."""
    mirror = tree(out).resolve().as_uri()
    scratch = tree(out) / ".check"
    try:
        ix = index(mirror, scratch, release)
    except ValueError as why:
        return [("APKINDEX", f"the kept indexes do not verify: {why}")]
    found = {f"{p.name}-{p.version}": p for p in ix.pkgs}
    out_list = []
    for name in wanted:
        pkg = found.get(name)
        if pkg is None:
            out_list.append((name, "not in the kept signed index"))
            continue
        try:
            files(mirror, scratch / "apk", pkg, release)
        except ValueError as why:
            out_list.append((name, str(why)))
    shutil.rmtree(scratch, ignore_errors=True)
    return out_list
