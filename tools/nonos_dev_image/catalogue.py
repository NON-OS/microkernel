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

"""Capsule features added to the capsules.json of the copy alone, each behind
its gate in tools/nonos-dev-image."""

import json

from . import paths, tree


def selftest_panic():
    """The capsule_linux of the selftest image is built with selftest-panic, so
    its boot shows the answer of the Terminal to a panic inside a box. Only
    here, in the capsules.json of the copy, for this profile: the next build of
    any other profile copies the file of the checkout back, and
    scripts/check_copy_only_features.py fails any committed build that names
    the feature."""
    catalogue_add(panicking)


def panicking(entries):
    """The entries of capsules.json with selftest-panic added to the
    cargo_features of capsule_linux, keeping any it already has
    (scripts/selftest_panic_fixture.py)."""
    return with_cargo_feature(entries, ("linux",), "selftest-panic")


def with_cargo_feature(entries, slugs, feature):
    """The entries of capsules.json with `feature` added, once, to the
    cargo_features of each capsule in `slugs`, keeping any it already has."""
    for e in entries:
        if e["slug"] in slugs:
            have = [f for f in e["cargo_features"].split(",") if f]
            e["cargo_features"] = ",".join(have + [feature] * (feature not in have))
    return entries


def catalogue_add(change):
    """The capsules.json of the copy rewritten by `change`, the copy only."""
    path = paths.TREE / "tools/nix/capsules.json"
    path.write_text(json.dumps(change(json.loads(path.read_text())), indent=1) + "\n")
    tree.commit()


SCENE_SLUGS = ("desktop-shell", "terminal")


def scene_direct():
    """The composed shot image: the desktop shell and the Terminal built with
    scene-direct, in the copy only, so a scene line typed in the Terminal
    places an app window to an exact rectangle;
    scripts/check_copy_only_features.py keeps it out of every committed
    build."""
    catalogue_add(lambda entries: with_cargo_feature(entries, SCENE_SLUGS, "scene-direct"))
