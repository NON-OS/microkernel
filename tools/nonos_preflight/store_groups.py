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
"""The store.json groups an image packs, as the seal chooses them
(nonos_seal/store.py). Pure, so test_preflight runs them on small tables."""

# The capsule that starts the development suites, as the seal names it.
LAUNCHER_FEATURE, LAUNCHER_GROUP = "nonos-capsule-spawn-proof", "spawn_proof"
# The capsule whose runtime image and suite are one pack in the store
# (userland/capsule_java_test), as the seal names it.
JAVA_TEST_FEATURE, JAVA_TEST_GROUP = "nonos-capsule-java-test", "java_test"
# The capsule whose R home and test files are one pack in the store
# (userland/capsule_r_test), as the seal names it.
R_TEST_FEATURE, R_TEST_GROUP = "nonos-capsule-r-test", "r_test"
# stage_pad and stage_page, where the kernel starts the stage reaper, as the
# seal names them.
STAGE_FEATURE, STAGE_GROUP = "nonos-capsule-stage-reaper", "stage"


def launcher(enabled):
    """The group of the files spawn_proof reads of itself, where the kernel
    starts it."""
    return [LAUNCHER_GROUP] if LAUNCHER_FEATURE in enabled else []


def packed(img, enabled):
    """The store.json groups the seal packs for this image (nonos_seal/media.py)."""
    store, dev = img.get("store", {}), not img["release"]
    groups = [g for g in ("demo", "media", "linux") if store.get(g, True)]
    groups += ["dev"] if dev else []
    groups += ["cpython_tests"] if store.get("cpython_tests") else []
    groups += ["std_tests"] if store.get("std_tests") and dev else []
    groups += ["wasm_spec"] if store.get("wasm_spec") and dev else []
    groups += launcher(enabled) if dev else []
    groups += [JAVA_TEST_GROUP] if JAVA_TEST_FEATURE in enabled and dev else []
    groups += [R_TEST_GROUP] if R_TEST_FEATURE in enabled and dev else []
    groups += [STAGE_GROUP] if STAGE_FEATURE in enabled and dev else []
    groups += ["wallpapers"] if "nonos-capsule-wallpaper-catalog" in enabled else []
    return groups
