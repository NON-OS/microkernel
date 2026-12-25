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
not the dependency info, fingerprints and incremental state beside them.
With tests, each test program cargo builds is compared too, found by the
JSON messages of `cargo test --no-run` and named by its target, since its
file sits under deps/ with a hash in its name."""

import json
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


def cargo_command(manifest, profile="release", triple=None, extra=(), offline=False, tests=False):
    """The cargo line of one build of the crate at `manifest` (relative to
    the tree): locked to its lock, the profile and target named. With tests,
    every test program is built and not run, and cargo says each file it
    made on standard output, one JSON message a line."""
    head = ["cargo", "test", "--no-run", "--message-format=json-render-diagnostics"] if tests else ["cargo", "build"]
    cmd = head + ["--locked", "--manifest-path", str(manifest), "--profile", profile]
    if triple:
        cmd += ["--target", triple]
    if offline:
        cmd.append("--offline")
    return cmd + list(extra)


def test_programs(messages):
    """{"test TARGET (KIND)": path} of each test program a run of `cargo test
    --no-run --message-format=json` reports in `messages` (its standard
    output); other lines are ignored."""
    out = {}
    for line in messages.splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if m.get("reason") != "compiler-artifact" or not m.get("executable"):
            continue
        if not m.get("profile", {}).get("test"):
            continue
        t = m.get("target", {})
        out[f"test {t.get('name')} ({','.join(t.get('kind', []))})"] = m["executable"]
    return out


def tested(messages):
    """{"test TARGET (KIND)": sha256} of each test program in `messages`."""
    from nonos_repro_twice import sha
    return {name: sha(path) for name, path in test_programs(messages).items()}
