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
"""The seL4 kernel and sel4bench image of the run, built from the pinned
manifest for x86_64 with the release, fast path and app flags the rows
need, and the tools that build needs, checked before it starts."""

import importlib.util
import os
import shutil
import subprocess

APPS_OFF = ("IRQUSER", "SCHED", "SIGNAL", "MAPPING", "SYNC", "FAULT", "SMP", "VCPU")

# What the x86_64 build ran with on 2026-12-21: host programs, and the
# Python modules the seL4 build scripts import.
TOOLS = ("cmake", "ninja", "gcc", "xmllint", "protoc", "cpio")
MODULES = ("jinja2", "ply", "elftools", "lxml", "six", "yaml", "jsonschema",
           "libarchive", "google.protobuf")


def missing():
    """The tools and modules the build needs that this machine lacks."""
    tools = [t for t in TOOLS if shutil.which(t) is None]
    mods = []
    for m in MODULES:
        try:
            if importlib.util.find_spec(m) is None:
                mods.append(m)
        except ModuleNotFoundError:
            mods.append(m)
    return tools + [f"python3 module {m}" for m in mods]


def build(pins, out, jobs):
    """The kernel and the sel4bench image, built into OUT/build; the build
    prints to OUT/build.log."""
    b = os.path.join(out, "build")
    shutil.rmtree(b, ignore_errors=True)
    os.makedirs(b)
    flags = ["-DPLATFORM=x86_64", "-DRELEASE=TRUE", "-DFASTPATH=TRUE", "-DHARDWARE=ON", "-DIPC=ON",
             *(f"-D{a}=OFF" for a in APPS_OFF)]
    with open(os.path.join(out, "build.log"), "w") as log:
        for argv in ([os.path.join(pins, "init-build.sh"), *flags], ["ninja", "-j", str(jobs)]):
            subprocess.run(argv, cwd=b, check=True, stdout=log, stderr=subprocess.STDOUT)
    return images(os.path.join(b, "images"))


def images(d):
    """(kernel, sel4bench image) in `d`; anything but one of each raises,
    so a stale or partial build is never booted."""
    kernel = [f for f in os.listdir(d) if f.startswith("kernel-")]
    app = [f for f in os.listdir(d) if f.startswith("sel4bench")]
    if len(kernel) != 1 or len(app) != 1:
        raise RuntimeError(f"images: expected one kernel and one sel4bench image, found {sorted(os.listdir(d))}")
    return os.path.join(d, kernel[0]), os.path.join(d, app[0])
