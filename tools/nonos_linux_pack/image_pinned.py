# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The index of a build held to a committed pin: only the name-versions
the entry pins, each taken from Alpine's signed index of today, or, for a
version Alpine no longer lists, from a kept Alpine tree, whose own signed
index is verified under the same pinned keys as today's. No other key
is trusted, and no version a pin does not name enters the build, so a
kept tree can only give back what the committed entry already names."""

import json
import subprocess
from pathlib import Path

from nonos_market_catalogue.alpine_index import signed_index
from nonos_market_catalogue.apkindex import text
from nonos_market_catalogue.fetch import fetch
from nonos_market_catalogue.sources import ARCH, BRANCHES, INDEX_CAP

from .image_index import Index

ROOT = Path(__file__).resolve().parents[2]
ENTRIES = "nonos-data/market/images"


def texts(mirror: str, cache: Path, release: str) -> list:
    """[(branch, index text)] of `mirror`, each verified under the pinned
    keys; ValueError naming why one could not be had."""
    out = []
    for at, branch in enumerate(BRANCHES):
        url = f"{mirror}/{release}/{branch}/{ARCH}/APKINDEX.tar.gz"
        out.append((at, text(signed_index(fetch(url, cache / f"{branch}-APKINDEX.tar.gz", INDEX_CAP, fresh=True)))))
    return out


def blocks(raw: bytes) -> list:
    """The entries of an index text, each as its bytes and its name-version."""
    out = []
    for block in raw.replace(b"\r\n", b"\n").split(b"\n\n"):
        fields = dict((l[:1], l[2:]) for l in block.split(b"\n") if len(l) >= 2 and l[1:2] == b":")
        if fields.get(b"P") and fields.get(b"V"):
            out.append((block + b"\n\n", f"{fields[b'P'].decode()}-{fields[b'V'].decode()}"))
    return out


def committed(entry: Path, package: str, root: Path = ROOT, run=subprocess.run) -> dict:
    """The entry at `entry`, when it is the committed pin of `package`: a
    file git tracks under nonos-data/market/images that names it; ValueError
    otherwise."""
    entry = Path(entry).resolve()
    if entry.parent != (Path(root) / ENTRIES).resolve():
        raise ValueError(f"{entry.name}: a build held to a pin reads a committed entry under {ENTRIES}")
    tracked = run(["git", "ls-files", "--error-unmatch", str(entry)], cwd=root, capture_output=True)
    if tracked.returncode != 0:
        raise ValueError(f"{ENTRIES}/{entry.name}: not committed, so it is no pin to hold a build to")
    e = json.loads(entry.read_text())
    if e.get("name") != package:
        raise ValueError(f"{ENTRIES}/{entry.name} pins {e.get('name')!r}, not {package!r}")
    return e


def pinned(pins: list, today, kept=None) -> tuple:
    """(Index, {name: source}, [name-versions from the kept tree]) holding
    each of `pins` once: from `today()` first, and from `kept()` for one
    today's index does not list. Each loader gives [(branch, text)]; the
    kept one is read only when a pin is not in today's. ValueError naming
    each pin neither lists."""
    want, ix, where, from_kept = list(dict.fromkeys(pins)), Index(), {}, []
    for source, load in (("today", today), ("kept", kept)):
        left = [p for p in want if p not in where]
        if not left or load is None:
            continue
        for at, raw in load():
            for block, name_version in blocks(raw):
                if name_version in left and name_version not in where:
                    ix.add(block, at)
                    where[name_version] = source
                    if source == "kept":
                        from_kept.append(name_version)
    missing = [p for p in want if p not in where]
    if missing:
        raise ValueError(f"pinned but listed by neither Alpine today nor a kept tree: {', '.join(missing)}"
                         + ("" if kept else " (no kept tree was given)"))
    return ix, {p.rsplit("-", 2)[0]: where[p] for p in want}, from_kept


def held(pkgs: list, pins: list) -> None:
    """ValueError unless the closure `pkgs` is exactly the pins."""
    got = {f"{p.name}-{p.version}" for p in pkgs}
    if got != set(pins):
        extra, short = sorted(got - set(pins)), sorted(set(pins) - got)
        raise ValueError("the closure over the pins is not the pins: "
                         + "; ".join(x for x in (f"more: {', '.join(extra)}" if extra else "",
                                                  f"fewer: {', '.join(short)}" if short else "") if x))
