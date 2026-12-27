# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""make full: the development twin of the standard profile with every app
and service of tools/nonos_config/full.py added, sealed with throwaway keys
(tools/nonos-full). The list is the one the Everything goal of make menu
chooses, so the two never part.

Before the build, the store's loaded bound is judged from the sizes the
build machine measured for the test image's store (tools/nonos_test_image):
the apps of the list are embedded in the kernel and pack nothing in the
store, so the full image's store is the test image's less its test groups,
and those sizes bound it from above. A group the full image packs and the
test image does not is refused here, since nothing measured it. After the
build, the kernel is held to the loader (kernel_fit) and the least memory it
boots in is said; at the end, every driver held back is named with why."""

import json
from pathlib import Path

from nonos_config import full
from nonos_preflight import checks, profiles, store_groups
from nonos_test_image import sizes

PROFILE = full.BASE
ATTR = f"{PROFILE}-dev"
IMAGE = f"target/dev/tree/target/release/{ATTR}/nonos.img"


class RoomError(ValueError):
    pass


def build_args(cat):
    """The arguments of tools/nonos-dev-image that build the full image."""
    args = ["--profile", PROFILE]
    for f in full.features(cat):
        args += ["--with-feature", f]
    return args


def twin(root):
    """The image record of the standard profile's development twin."""
    return dict(profiles.images(profiles.load(Path(root))))[ATTR]


def groups(img, adds):
    """The store groups the seal packs for `img` with the kernel features `adds` on."""
    return store_groups.packed(img, sorted(set(img["enabled"]) | set(adds)))


def judge(full_groups, test_groups, rows, rest, store_json):
    """(lines, failed): the loaded bound of the full image's store, at most
    what the pinned sizes of the test image's store say once the entries of
    the groups the full image does not pack are taken out. `rest`, the sum
    of the small entries, stays whole, so the figure is a bound from above."""
    unmeasured = sorted(set(full_groups) - set(test_groups))
    if unmeasured:
        return [f"the full image packs the store group {', '.join(unmeasured)}, which the test image "
                f"does not, and nothing measured it: write its sizes in {sizes.SIZES}"], True
    kept = {e["path"] for g in full_groups for e in store_json.get(g, [])}
    loaded = sorted(((s, p) for s, p in rows if p in kept and not checks.in_region(p) and not checks.streamed(p)),
                    reverse=True)
    total = sum(s for s, _ in loaded) + rest
    if total > checks.MAX_PAYLOAD:
        named = ", ".join(f"{p} ({s})" for s, p in loaded[:checks.LARGEST])
        return [f"the store loads up to {total} bytes, {total - checks.MAX_PAYLOAD} over {checks.MAX_PAYLOAD}; "
                f"the largest: {named}"], True
    return [f"the store loads at most {total} of {checks.MAX_PAYLOAD} bytes, at least "
            f"{checks.MAX_PAYLOAD - total} left (the sizes in {sizes.SIZES})"], False


def room(root, cat, test_features):
    """judge() over the checkout at `root`: the full set's groups against the
    test image's, whose kernel features are `test_features`."""
    root = Path(root)
    img = twin(root)
    rows, rest = sizes.read((root / sizes.SIZES).read_text())
    store_json = json.loads((root / sizes.STORE_JSON).read_text())
    return judge(groups(img, full.features(cat)), groups(img, test_features), rows, rest, store_json)


def held_back_lines(cat):
    """One line a driver the full image leaves out, with why."""
    return [f"left out: {d}: {why} ({full.INVENTORY})" for d, why in full.held_back(cat)]
