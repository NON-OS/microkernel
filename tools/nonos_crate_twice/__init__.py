# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""One crate built twice on the host, its outputs compared file by file
(tools/nonos-crate-twice).

A lane that changes a crate can show the crate builds the same bytes twice
without building an image. The two builds are of one commit, each from a
`git archive` copy at one path with no cargo state kept between them, under
the two environments tools/nonos_repro_twice gives: another time zone,
locale, umask and SOURCE_DATE_EPOCH. What is compared is what cargo leaves
in the output directory of the profile: each program, library and archive,
not the dependency info, fingerprints and incremental state beside them."""

import os
from pathlib import Path

# Outputs cargo writes into target/[TRIPLE/]PROFILE: a library or archive by
# suffix, a program as a file with no suffix that is executable.
LIBRARY = (".rlib", ".a", ".so", ".dylib", ".dll", ".lib", ".wasm", ".efi", ".elf", ".exe")
SKIP = (".d", ".pdb", ".cargo-lock", ".json")


def profile_dir(target, profile, triple=None):
    """The directory cargo writes the outputs of a profile into."""
    name = "debug" if profile == "dev" else profile
    return Path(target) / triple / name if triple else Path(target) / name


def outputs(directory):
    """{file name: sha256} of each program, library and archive cargo left
    directly in `directory`; the dependency info and the state cargo keeps
    for itself are left out."""
    from nonos_repro_twice import sha
    d = Path(directory)
    out = {}
    if not d.is_dir():
        return out
    for p in sorted(d.iterdir()):
        if not p.is_file() or p.name.endswith(SKIP):
            continue
        if p.suffix in LIBRARY or (not p.suffix and os.access(p, os.X_OK)):
            out[p.name] = sha(p)
    return out


def cargo_command(manifest, profile="release", triple=None, extra=(), offline=False):
    """The cargo line of one build of the crate at `manifest` (relative to
    the tree): locked to its lock, the profile and target named."""
    cmd = ["cargo", "build", "--locked", "--manifest-path", str(manifest), "--profile", profile]
    if triple:
        cmd += ["--target", triple]
    if offline:
        cmd.append("--offline")
    return cmd + list(extra)
