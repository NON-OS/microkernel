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
"""Bits only a development seal grants (CAPSULE_DEV_OPTIONAL_CAPS,
tools/nonos_seal/capsules.py dev_caps). In a development audit they count
as granted. In a release audit a call that needs one is refused on a release
image, so --strict takes it only when a host test, named here, proves the
the code of capsule goes on without it."""

import re

# slug: (file, test) proving the release path without the dev bits of the capsule.
DEV_DEGRADES = {
    "vfs": ("userland/fs_proofs/src/vfs_pkg_tests.rs",
            "without_the_drive_right_pkg_is_absent_and_the_store_serves"),
    "tide": ("userland/capsule_tide_proofs/src/drive_refused_tests.rs",
             "without_drive_models_the_drive_is_not_found_and_nothing_is_read"),
    "terminal": ("userland/nonos_dev/tests/release.rs",
                 "a_release_terminal_neither_tags_nor_starts_and_says_why"),
}


def proof(root, slug):
    """`file::test` when DEV_DEGRADES names a #[test] that is there, else None."""
    if slug not in DEV_DEGRADES:
        return None
    path, test = DEV_DEGRADES[slug]
    try:
        text = (root / path).read_text()
    except OSError:
        return None
    if re.search(r"#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn\s+" + re.escape(test) + r"\s*\(", text):
        return f"{path}::{test}"
    return None


def release_only_needs(assess, capsule, uses, kernel, root_crate, missing):
    """The needs `missing` those of (a release audit) that the dev bits satisfy."""
    if not capsule.dev_optional:
        return set()
    capsule.development = True
    try:
        dev_missing = assess(capsule, uses, kernel, root_crate)[1]
    finally:
        capsule.development = False
    return {n for n, _ in missing} - {n for n, _ in dev_missing}
