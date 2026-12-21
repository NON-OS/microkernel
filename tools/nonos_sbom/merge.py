# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The bill whole again from the slices licences.py finished one at a time.

A darwin build writes every input path into one sandbox profile, which
holds at most 64 KiB, and the pinned tarballs of every crate outgrow it, so
tools/nix/sbom.nix reads the licences a slice of crates at a time. Each
cargo component of the bill takes the licences of the same component in a
slice, matched on every field it has; one no slice holds is refused, so a
slice left out cannot drop the licences it would have read.

    python3 -m nonos_sbom.merge BOM OUT SLICE...
    BOM    the bill as tools/nix/sbom.nix writes it from the pins
    SLICE  a bill licences.py finished, holding some of its components
"""

import json
import sys


class MergeError(ValueError):
    pass


def key(component):
    """The component without its licences, as one canonical string."""
    rest = {k: v for k, v in component.items() if k != "licenses"}
    return json.dumps(rest, sort_keys=True, separators=(",", ":"))


def merge(bom, slices):
    """The bill with the licences of each cargo component from the slices."""
    found = {}
    for part in slices:
        for c in part.get("components", []):
            found[key(c)] = c.get("licenses")
    for c in bom.get("components", []):
        if not c.get("purl", "").startswith("pkg:cargo/"):
            continue
        if key(c) not in found:
            raise MergeError(f"{c.get('name')} {c.get('version')}: in no slice")
        # A git crate whose tree vendor.nix cannot pin has none, as before.
        if found[key(c)] is not None:
            c["licenses"] = found[key(c)]
    return bom


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    with open(argv[1], encoding="utf-8") as f:
        bom = json.load(f)
    slices = []
    for path in argv[3:]:
        with open(path, encoding="utf-8") as f:
            slices.append(json.load(f))
    merge(bom, slices)
    with open(argv[2], "w", encoding="utf-8") as f:
        json.dump(bom, f, sort_keys=True, separators=(",", ":"))


if __name__ == "__main__":
    main(sys.argv)
