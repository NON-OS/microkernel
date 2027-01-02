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

"""Which capsules a unit reaches, the cargo check of one, and what its
output says: passed, failed, or unchecked for an input only the image
build makes (a file it embeds, a variable the build sets), named. A capsule
whose build script wants a variable only for a release build is checked
again in the debug profile, and said so."""

import json
import os
import re
import subprocess
from pathlib import Path

from tools.nonos_proofs_affected import inputs

CATALOGUE = "tools/nix/capsules.json"
TARGET = "x86_64-nonos-user"
# An input the image build makes and a checkout does not hold: a file a
# capsule embeds (include_bytes!, include_str!), or a variable the build
# exports that env! reads.
MISSING = [
    re.compile(r"couldn't read `?([^`\n]+?)`?(?::| \(| because)"),
    re.compile(r"environment variable `([A-Za-z0-9_]+)` not defined at compile time"),
]
# What cargo and rustc add after the errors themselves.
SUMMARY = re.compile(r"^error: (could not compile|aborting due to|build failed)")
# A build script that stops for a variable the image build sets, as
# nonos_linux_policy does without NONOS_LINUX_USERLAND.
BUILD_SCRIPT = re.compile(r"^error: failed to run custom build command for")
NOT_SET = re.compile(r"\b([A-Z][A-Z0-9_]{2,}) is not set\b")
# The platform layer of std for NONOS, which toolchain/nonos-std/apply.sh
# lays into a toolchain's source (the dev shell's has it); a capsule that
# builds std needs it.
PAL = Path("lib/rustlib/src/rust/library/std/src/sys/pal/nonos")
# What a capsule passed in the debug profile is said to be.
DEBUG = "checked in the debug profile"


def capsules(root):
    """The catalogue entries cargo compiles for x86_64-nonos-user."""
    entries = json.loads((Path(root) / CATALOGUE).read_text())
    return [e for e in entries if e["target"] == TARGET and not e["prebuilt"]]


def changed(root, base):
    """The files that differ between `base` and HEAD, as absolute paths."""
    out = subprocess.run(["git", "-C", str(root), "diff", "--no-renames", "--name-only", f"{base}...HEAD"],
                         check=True, capture_output=True, text=True).stdout
    return [(Path(root) / line).resolve() for line in out.splitlines() if line]


def reached(root, entries, paths):
    """Each entry whose crate compiles or reads one of `paths`: its own
    directory, a path dependency's, or a file it mounts or embeds."""
    root = Path(root).resolve()
    paths = set(paths)
    above = paths.union(*(p.parents for p in paths))
    out = []
    for e in entries:
        dirs, files = inputs.inputs(root / e["dir"], root)
        if not paths.isdisjoint(files) or not above.isdisjoint(dirs):
            out.append(e)
    return out


def command(root, e, release=True):
    """The cargo check of entry `e`, with the flags the flake builds it with;
    in the debug profile when not `release`."""
    cmd = ["cargo", "check", *(["--release"] if release else []), "--quiet", "--message-format=short",
           "--target", str(Path(root) / "userland" / f"{TARGET}.json"), f"-Zbuild-std={e['build_std']}"]
    if e["build_std_features"]:
        cmd.append(f"-Zbuild-std-features={e['build_std_features']}")
    if e["cargo_features"]:
        cmd += ["--features", e["cargo_features"]]
    return cmd


def environment(target_dir, release=True):
    env = dict(os.environ)
    if not release:
        # A flake lane counts as shipping in any profile (nonos_linux_policy's
        # guard.rs), so the debug check is a plain dev build.
        env.pop("NONOS_IN_FLAKE", None)
    env["CARGO_TARGET_DIR"] = str(target_dir)
    env["CARGO_INCREMENTAL"] = "0"
    # The backend the flake pins (tools/nix/capsules.nix), so a check reads
    # the same code a build compiles.
    env["RUSTFLAGS"] = '--cfg curve25519_dalek_backend="serial" -Zlocation-detail=none'
    return env


def std_layer(root, e):
    """None when the capsule can be checked here, else the input it lacks: a
    capsule that builds std needs the NONOS platform layer in the toolchain
    the crate's rust-toolchain.toml picks."""
    if "std" not in e["build_std"].split(","):
        return None
    r = subprocess.run(["rustc", "--print", "sysroot"], cwd=Path(root) / e["dir"], capture_output=True, text=True,
                       check=False)
    if r.returncode == 0 and (Path(r.stdout.strip()) / PAL).is_dir():
        return None
    return "the NONOS std platform layer in the toolchain (toolchain/nonos-std/apply.sh; the dev shell has it)"


def verdict(rc, output):
    """("passed", ""), ("unchecked", the inputs missing) or ("failed", the errors)."""
    if rc == 0:
        return "passed", ""
    errors = [line for line in output.splitlines()
              if (line.startswith("error") or ": error" in line) and not SUMMARY.match(line)]
    missing = []
    for line in errors:
        found = next((m.group(1) for m in (p.search(line) for p in MISSING) if m), None)
        if found is None and BUILD_SCRIPT.match(line):
            found = ", ".join(sorted(set(NOT_SET.findall(output)))) or None
        if found is None:
            return "failed", "\n".join(errors[:6]) or output.strip()[-600:]
        missing.append(found)
    if missing:
        return "unchecked", ", ".join(sorted(set(missing)))
    return "failed", output.strip()[-600:] or f"cargo exited {rc}"


def release_only(rc, output):
    """Whether the check stopped only at build scripts that want a variable
    of the image build, as nonos_linux_policy does for a release build alone,
    so the debug profile may still compile the capsule."""
    errors = [line for line in output.splitlines()
              if (line.startswith("error") or ": error" in line) and not SUMMARY.match(line)]
    return verdict(rc, output)[0] == "unchecked" and all(BUILD_SCRIPT.match(line) for line in errors)
