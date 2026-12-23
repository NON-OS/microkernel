# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The capability ceiling of an image make builds: every bit a capsule of
the image declares in its caps_ceiling and no other, as the flake writes one
per profile (tools/nix/image.nix, ceilingOf). The committed ceiling belongs to
the sealed set, whichever capsules a person chose, so the kernel build is given
this one through NONOS_IMAGE_CEILING. A release kernel takes the sealed file
alone (build_baked_trust_rule.rs), and an image with no capsule has nothing to
bound, so none is written for either."""

import json
import struct
from pathlib import Path

from . import guards

CATALOGUE = "tools/nix/capsules.json"
RELEASE = "nonos-release"


def carried(root, features):
    """(the capsules the features embed, whether the build is a release)."""
    on = guards.closure(root, features)
    catalogue = json.loads((Path(root) / CATALOGUE).read_text())
    return [e for e in catalogue if e["feature"] in on], RELEASE in on


def of(capsules):
    bits = 0
    for e in capsules:
        bits |= int(e["caps_ceiling"], 16)
    return bits


def write(root, features, out):
    """Write the ceiling of `features` to `out`; None, and no file, for a
    release build or one that embeds no capsule."""
    out = Path(out)
    capsules, release = carried(root, features)
    if release or not capsules:
        out.unlink(missing_ok=True)
        return None
    out.parent.mkdir(parents=True, exist_ok=True)
    blob = struct.pack("<Q", of(capsules))
    # Untouched when it is the same, so the kernel is not built again for it.
    if not out.is_file() or out.read_bytes() != blob:
        out.write_bytes(blob)
    return of(capsules), len(capsules)
