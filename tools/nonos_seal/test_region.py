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

"""The read-only data of development test runners, laid in NONOS-TOOLS
(ADR 0024) and never in the store.

A store group entry whose path is /toolchains/<name>/<file> is a pack its
runner reads, far past what vfs loads (the packs of java-test and r-test).
The seal takes it out of the store and packs it as the bundle <name>,
holding <file>, which vfs serves at that same path. A pack is data, never a
program the kernel admits by certificate: what checks its bytes is the
kernel, which reads every 64 KiB chunk of a bundle against the root it
bakes, so a changed disk is refused at the read and never run.

The kernel takes those roots from the records tools/nix/image.nix makes of
the same upstream files, through NONOS_TOOLCHAIN_RECORDS, which a release
kernel refuses; it leaves them in its output as toolchain-records.bin. The
seal lays a region only when its bundles have exactly those records, then
reads the region back from the image, chunk by chunk, against them."""

import os
import shutil
import sys

PREFIX = "/toolchains/"
# Where the kernel output names the records it baked (tools/nix/image.nix).
KERNEL_RECORDS = "toolchain-records.bin"


def place(path):
    """(name, file) of a region path /toolchains/<name>/<file>, or None for a
    store path. Any other shape under /toolchains stops the seal: vfs would
    serve nothing there, and the store never loads it."""
    if not path.startswith(PREFIX):
        return None
    parts = path[len(PREFIX):].split("/")
    if len(parts) != 2 or not all(parts) or any(p in (".", "..") for p in parts):
        sys.exit(f"  tools/nix/store.json: {path} is not /toolchains/<name>/<file>")
    return parts[0], parts[1]


def split(words):
    """The `--entry PATH=FILE` words of the store, and the region entries
    (name, file, source) taken out of them, in the order given."""
    store, region, names = [], [], set()
    pairs = [w for w in words if w != "--entry"]
    for pair in pairs:
        path, _, src = pair.partition("=")
        where = place(path)
        if where is None:
            store += ["--entry", pair]
            continue
        if where[0] in names:
            sys.exit(f"  tools/nix/store.json: the bundle {where[0]} is named twice; one pack a bundle")
        names.add(where[0])
        region.append((where[0], where[1], src))
    return store, region


def pack(step, tools, region, work):
    """The bundle file of each region entry, packed to the budget its name
    keeps (tools/nonos_toolchain/src/budget.rs); [] when there is none."""
    if not region:
        return []
    out = os.path.join(work, "test-region")
    shutil.rmtree(out, ignore_errors=True)
    bundles = []
    for name, file, src in region:
        if not os.path.isfile(src):
            sys.exit(f"  the pack of {name}, {src}, was not built")
        tree = os.path.join(out, "trees", name)
        os.makedirs(tree)
        shutil.copyfile(src, os.path.join(tree, file))
        budget = step.run(tools.toolchain, "budget", name, capture=True).strip()
        bundle = os.path.join(out, f"{name}.tc")
        step.run(tools.toolchain, "pack", name, tree, bundle, budget)
        bundles.append(bundle)
    return bundles


def records(kernel_out):
    """The records file the kernel in `kernel_out` baked."""
    path = os.path.join(kernel_out, KERNEL_RECORDS)
    if not os.path.isfile(path):
        sys.exit(f"  the kernel output {kernel_out} names no {KERNEL_RECORDS}, so no region can be held to it")
    return path


def refuse_both(bundles, given):
    """A development image ships either the packs of its test runners or
    toolchains named with --toolchain: the kernel bakes one records file."""
    if bundles and given:
        sys.exit("  this image lays the packs of its test runners in NONOS-TOOLS, and its kernel bakes only "
                 "their records; build the toolchains of --toolchain into another image")
