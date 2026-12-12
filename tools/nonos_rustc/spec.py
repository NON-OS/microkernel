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
"""The target rustc on NONOS builds for: the spec the tree already has for
x86_64-nonos-user (userland/x86_64-nonos-user.json), unchanged. The build
of rustc finds it by name in RUST_TARGET_PATH, and the sysroot carries it as
lib/rustlib/x86_64-nonos-user/target.json, where rustc looks for the spec of
a target it was not built with."""

import json
import shutil
from pathlib import Path

from . import pins

SPEC = "userland/x86_64-nonos-user.json"

# What the recipe takes from the spec: std of toolchain/nonos-std (its
# platform layer is keyed on the vendor), no dynamic linking (so no
# proc-macro, procmacro.py), and programs linked by rust-lld as static PIEs.
HELD = {"vendor": "nonos", "os": "none", "executables": True, "linker": "rust-lld",
        "linker-flavor": "ld.lld", "static-position-independent-executables": True}


def check(spec):
    """The keys of HELD the spec does not hold as the recipe takes them."""
    off = [k for k, v in HELD.items() if spec.get(k) != v]
    if spec.get("dynamic-linking", False):
        off.append("dynamic-linking")
    return off


def target_path(root, out):
    """OUT/x86_64-nonos-user.json, the spec of the tree, for RUST_TARGET_PATH;
    refused when it no longer holds what the recipe takes. Returns OUT."""
    src = Path(root) / SPEC
    off = check(json.loads(src.read_text()))
    if off:
        raise SystemExit(f"{SPEC}: not as userland/nonos_rustc takes it: {', '.join(off)}")
    Path(out).mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, Path(out) / f"{pins.TARGET}.json")
    return Path(out)
