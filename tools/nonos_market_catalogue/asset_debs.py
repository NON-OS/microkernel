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

"""The Debian closure a recipe holds itself: `debs`, one line a package,
`<name> <version> <pool file> <sha256>` as asset_needs.py writes the
content's pins, and `pool`, the archive root that keeps every one of those
files, a dated snapshot that stays available (Kali's quarterly ones under
old.kali.org). A build reads no index: it fetches each file from the pool
by its path, holds it to its pinned sha256 and refuses, by name, one that
is missing or differs. So the same recipe gives the same content on any
later day, whatever the rolling index says by then.

`tools/nonos-source-asset --pin-debs SNAPSHOT` resolves the closure once,
from that snapshot's index, and writes the lines for the recipe."""

import hashlib
import re
import urllib.parse
from pathlib import Path

from .asset_needs import names, parse

POOL = "https://old.kali.org/kali"
URL = re.compile(r"https://[a-z0-9][a-z0-9-]*(\.[a-z0-9][a-z0-9-]*)+(/[A-Za-z0-9._~-]+)*")


def checked(recipe: dict, name: str) -> list:
    """The recipe's pins, or ValueError: its pool an https root, its debs
    pins that parse, and every need among them."""
    pool, debs = recipe.get("pool", ""), recipe.get("debs", "")
    if not URL.fullmatch(pool) or "/." in pool:
        raise ValueError(f"{name}: its pool is not an https archive root")
    pins = parse(debs)
    missing = [n for n in names(recipe["needs"]) if n not in {p[0] for p in pins}]
    if missing:
        raise ValueError(f"{name}: its debs pin none of its needs {' '.join(missing)}")
    return pins


def url(pool: str, file: str) -> str:
    return f"{pool.rstrip('/')}/{urllib.parse.quote(file)}"


def fetched(pins: list, pool: str, cache: Path, get) -> dict:
    """{package: .deb bytes} for every pin, each held to its sha256, or
    ValueError naming the first package missing or changed. `get(url)`
    returns the bytes or raises OSError; a cached file that no longer holds
    its pin is dropped and fetched again."""
    out = {}
    for name, version, file, sha in pins:
        kept = cache / f"{sha}.deb"
        if kept.is_file() and hashlib.sha256(kept.read_bytes()).hexdigest() == sha:
            out[name] = kept.read_bytes()
            continue
        kept.unlink(missing_ok=True)
        at = url(pool, file)
        try:
            body = get(at)
        except OSError as why:
            raise ValueError(f"{name} {version}: {at} is missing ({why}); nothing written") from None
        got = hashlib.sha256(body).hexdigest()
        if got != sha:
            raise ValueError(f"{name} {version}: {at} has sha256 {got}, the recipe pins {sha}; nothing written")
        cache.mkdir(parents=True, exist_ok=True)
        part = kept.with_name(kept.name + ".part")
        part.write_bytes(body)
        part.replace(kept)
        out[name] = body
    return out
