# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""How the Alpine packages an image entry pins stand against the signed
index Alpine serves today: each pinned name and version, and what today's
index lists under that name, if anything. An image is built only from the
packages its entry pins, so a pin today's index no longer lists is one
that build can not take from today's tree."""

import json
from pathlib import Path

from . import make, pins

# Alpine's own tree, as tools/nonos-mirror-folder reads it by default.
MIRROR = "https://dl-cdn.alpinelinux.org/alpine"


def split(pinned: str) -> tuple:
    """(name, version) of a pinned "name-version-rN"; ValueError otherwise."""
    parts = pinned.rsplit("-", 2)
    if len(parts) != 3 or not parts[0] or not parts[2].startswith("r"):
        raise ValueError(f"{pinned!r} is not a pinned name-version-rN")
    return parts[0], f"{parts[1]}-{parts[2]}"


def entry(root: Path, package: str) -> dict:
    """The entry that pins the image of `package`."""
    return json.loads((Path(root) / pins.IMAGES / f"linux.nonos-image-{package}.json").read_text())


def drifted(packages: list, ix) -> list:
    """[(name, pinned, now)] for each pinned "name-version" of `packages`
    that the index `ix` does not list at that version; `now` is the
    version it lists, or None when it lists no package of that name."""
    out = []
    for p in packages:
        name, version = split(p)
        got = ix.listed(name)
        if got is None or got.version != version:
            out.append((name, version, got.version if got else None))
    return out


def today(release: str, cache: Path, mirror: str = MIRROR, index=None):
    """Today's signed index of `release`, verified under the pinned keys;
    ValueError naming why it could not be read."""
    if index is None:
        from nonos_linux_pack.image_build import index
    try:
        return index(mirror, Path(cache), release)
    except (OSError, ValueError) as why:
        raise ValueError(f"Alpine {release}: no signed index read from {mirror}: {why}") from None


def said(package: str, e: dict, release: str, moved) -> str:
    """One line on the pins of `package` against Alpine `release` today:
    `moved` is drifted(...), or the why of an index that could not be read."""
    head = f"{package} {e['version']} (Alpine {release})"
    if isinstance(moved, str):
        return f"{head}: what Alpine has now is unknown: {moved}"
    if not moved:
        return f"{head}: Alpine has every pinned package at its pin now"
    return f"{head}: " + ", ".join(
        f"{n} pinned {v}, Alpine has {now if now else 'no such package'} now" for n, v, now in moved)


def against_today(root: Path, packages: list, cache: Path, mirror: str = MIRROR, index=None) -> dict:
    """{package: said(...)} for each image of `packages`, each release's
    index read once."""
    seen, out = {}, {}
    for p in packages:
        if p not in make.IMAGES:
            continue
        release = make.release_of(p)
        if release not in seen:
            try:
                seen[release] = today(release, Path(cache) / release, mirror, index)
            except ValueError as why:
                seen[release] = str(why)
        e = entry(root, p)
        ix = seen[release]
        out[p] = said(p, e, release, ix if isinstance(ix, str) else drifted(e["packages"], ix))
    return out
