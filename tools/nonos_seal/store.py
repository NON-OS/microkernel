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

"""Resolve image store entries from the selected profile and build outputs."""

import json
import os
import subprocess
import sys

from . import capsules, dev_scope, zone_pack

# spawn_proof (userland/capsule_spawn_proof) waits for its own image and reads
# each copy of itself it starts from the store, before it starts a suite: its
# files go in the store wherever the kernel starts it, which is this feature.
LAUNCHER_FEATURE, LAUNCHER_GROUP = "nonos-capsule-spawn-proof", "spawn_proof"
# java-test (userland/capsule_java_test) places the runtime image and its
# suite from one pack in the store, too large for the program to carry: the
# pack goes in the store wherever the kernel names java-test.
JAVA_TEST_FEATURE, JAVA_TEST_GROUP = "nonos-capsule-java-test", "java_test"
# r-test (userland/capsule_r_test) places the R home and its test files from
# one pack in the store, likewise: the pack goes in the store wherever the
# kernel names r-test.
R_TEST_FEATURE, R_TEST_GROUP = "nonos-capsule-r-test", "r_test"
# stage_pad and stage_page, the images the stage tests ask the installer to
# load (mk/43-store-stage.mk): in the image whose kernel starts the stage
# reaper, the one kernel feature only the stage lane turns on.
STAGE_FEATURE, STAGE_GROUP = "nonos-capsule-stage-reaper", "stage"


def store_entries(store, capsules_out, linux_out, catalogue, enabled, out):
    """Resolve the selected store groups to files used by the image packer.

    Refuse development-only suites in a release profile and propagate packing
    errors. Include the wallpaper collection when its capsule is enabled, and
    make the sample media (tools/nonos-sample-media) the media group names.
    """
    by_bin = {f"{e['dir']}/target/{e['target']}/release/{e['bin']}": os.path.join(capsules_out, e["slug"], e["bin"])
              for e in catalogue}
    with open("tools/nix/store.json") as f:
        groups = json.load(f)
    entries = []
    wanted = [g for g in ("demo", "media", "linux") if store.get(g, True)]
    # Include development test files only where their capsules were enrolled.
    if capsules.DEVELOPMENT:
        wanted.append("dev")
    # Include the CPython suite only when the profile requests it.
    if store.get("cpython_tests", False):
        wanted.append("cpython_tests")
    # The std test suite likewise, and only where its capsule was enrolled: a
    # release that asks for it is refused, never sealed without it.
    if store.get("std_tests", False):
        if not capsules.DEVELOPMENT:
            sys.exit("  nonos.toml: [store] std_tests is for development images only; "
                     "a release seal refuses it")
        wanted.append("std_tests")
    # The wasm spec tests, wasm and the suite likewise (userland/capsule_wasm_spec).
    if store.get("wasm_spec", False):
        if not capsules.DEVELOPMENT:
            sys.exit("  nonos.toml: [store] wasm_spec is for development images only; "
                     "a release seal refuses it")
        wanted.append("wasm_spec")
    # The files spawn_proof reads of itself, in the image whose kernel starts
    # it, and the packs of java-test and r-test, in the image whose kernel
    # names each.
    for feature, group in ((LAUNCHER_FEATURE, LAUNCHER_GROUP), (JAVA_TEST_FEATURE, JAVA_TEST_GROUP),
                           (R_TEST_FEATURE, R_TEST_GROUP), (STAGE_FEATURE, STAGE_GROUP)):
        if feature in enabled:
            if not capsules.DEVELOPMENT:
                sys.exit(f"  {feature} is for development images only; a release seal refuses it")
            wanted.append(group)
    if "nonos-capsule-wallpaper-catalog" in enabled:
        wanted.append("wallpapers")
    dev_scope.refuse_store(groups, wanted, dev_scope.dev_rows())
    for group in wanted:
        for entry in groups[group]:
            src = entry["file"]
            if src in by_bin:
                src = by_bin[src]
            elif src.startswith("target/upstream-"):
                src = upstream_file(capsules_out, src)
            elif src.startswith("target/linux-userland/"):
                src = os.path.join(linux_out, os.path.relpath(src, "target/linux-userland"))
            elif src.startswith("target/sample-media/"):
                made = os.path.join(out, "sample-media")
                if not os.path.isdir(made):
                    subprocess.run(["python3", "tools/nonos-sample-media", "pack", made], check=True)
                src = os.path.join(made, os.path.basename(src))
            elif src == "target/wallpapers/collection":
                src = os.path.join(out, "wallpapers", "collection")
                subprocess.run(["python3", "tools/nonos-wallpaper-pack", "pack", src], check=True)
            entries += ["--entry", f"{entry['path']}={src}"]
    return entries + zoneinfo_entries(out)


def zoneinfo_entries(out):
    """Place the pinned rules and leap seconds at the libc++ data paths, and
    the pack of compiled zones where the C library looks (zone_pack.py)."""
    root = os.environ.get("NONOS_TIMEZONE_DATA")
    if not root:
        sys.exit("  native time zone data requires the pinned seal environment")
    entries = []
    for name in ("tzdata.zi", "leap-seconds.list"):
        source = os.path.join(root, name)
        if not os.path.isfile(source) or os.path.getsize(source) == 0:
            sys.exit(f"  native time zone data is missing or empty: {name}")
        entries += ["--entry", f"/usr/share/zoneinfo/{name}={source}"]
    zones = zone_pack.write(root, os.path.join(out, "zoneinfo", "tzdata"))
    return entries + ["--entry", f"/usr/share/zoneinfo/tzdata={zones}"]


def upstream_file(capsules_out, src):
    """Resolve a target/upstream path within the corresponding capsule output."""
    slug, rest = src[len("target/upstream-"):].split("/", 1)
    return os.path.join(capsules_out, slug, rest)
