# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The loaded bound of the test image's store, judged in its first minute
from the sizes the build machine measured (store-sizes.txt), long before a
build could say the same at its end.

The store loads every entry but the streamed ones and the packs under
/toolchains/, which the seal lays in NONOS-TOOLS (tools/nonos_seal/test_region.py);
vfs loads at most MAX_PAYLOAD bytes of the rest. The pinned packs must be
the very entries the store groups send to the region, so the sizes judge
the image as it is built."""

import json
from pathlib import Path

from nonos_preflight import checks

SIZES = "tools/nonos_test_image/store-sizes.txt"
STORE_JSON = "tools/nix/store.json"


class SizesError(ValueError):
    pass


def read(text):
    """[(bytes, path)] of the entries and the bytes of the rest, from the
    text of store-sizes.txt."""
    rows, rest = [], None
    for n, line in enumerate(text.splitlines(), 1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        size, _, path = line.partition(" ")
        if not size.isdigit() or not path:
            raise SizesError(f"{SIZES}:{n}: want BYTES PATH, got {line!r}")
        if path == "rest":
            if rest is not None:
                raise SizesError(f"{SIZES}:{n}: a second rest line")
            rest = int(size)
        elif not path.startswith("/") or path in (p for _, p in rows):
            raise SizesError(f"{SIZES}:{n}: {path} is no store path, or is named twice")
        else:
            rows.append((int(size), path))
    if rest is None:
        raise SizesError(f"{SIZES}: no rest line")
    return rows, rest


def region_paths(store_json):
    """Every path the store groups send to NONOS-TOOLS."""
    return sorted(e["path"] for g, entries in store_json.items() if isinstance(entries, list)
                  for e in entries if checks.in_region(e["path"]))


def judge(rows, rest, region):
    """(lines to print, failed): the room left of the loaded bound, or the
    bytes over it with the largest entries named. `region` is what the store
    groups send to NONOS-TOOLS, which the pinned packs must be."""
    pinned = sorted(p for _, p in rows if checks.in_region(p))
    if pinned != sorted(region):
        return [f"{SIZES} pins the region entries {pinned}, and the store groups send {sorted(region)}; "
                "write the sizes of the image as it is"], True
    loaded = sorted(((s, p) for s, p in rows if not checks.in_region(p) and not checks.streamed(p)), reverse=True)
    total = sum(s for s, _ in loaded) + rest
    if total > checks.MAX_PAYLOAD:
        named = ", ".join(f"{p} ({s})" for s, p in loaded[:checks.LARGEST])
        return [f"the store loads {total} bytes, {total - checks.MAX_PAYLOAD} over {checks.MAX_PAYLOAD}; "
                f"the largest: {named}"], True
    return [checks.room(total) + f" (the sizes in {SIZES})"], False


def check(root):
    """judge() over the files of the checkout at `root`."""
    root = Path(root)
    rows, rest = read((root / SIZES).read_text())
    return judge(rows, rest, region_paths(json.loads((root / STORE_JSON).read_text())))
