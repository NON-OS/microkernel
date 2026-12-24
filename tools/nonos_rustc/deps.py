# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The rlib of a dependency of cargo that rustc-test names with --extern
(userland/nonos_rustc/test/host.sh). A target directory can hold more than
one build of a crate, as cargo builds one per set of features, so the rlib
is the one whose file hash libcargo.rlib names: the metadata of a crate
records the file name suffix of each crate it depends on."""

from pathlib import Path


def pick(deps, lib, name):
    """The path of lib<name>-<hash>.rlib in deps whose -<hash> the rlib at
    lib names; SystemExit unless exactly one does."""
    prefix = f"lib{name}-"
    found = sorted(Path(deps).glob(f"{prefix}*.rlib"))
    named = Path(lib).read_bytes()
    hit = [p for p in found if f"-{p.stem[len(prefix):]}".encode() in named]
    if len(hit) != 1:
        held = ", ".join(p.name for p in found) or "none"
        raise SystemExit(f"{lib}: names {len(hit)} of the {name} rlibs in {deps} ({held}), not one")
    return str(hit[0])
