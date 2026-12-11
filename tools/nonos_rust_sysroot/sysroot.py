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
"""The sysroot made: the spec of the target with the startup object named, std
built once for it, and the files laid out where rustc looks."""

import json
import os
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

TARGET = "x86_64-nonos-user"
# The startup object every std program links (toolchain/nonos-rt); a capsule
# build passes it as -Clink-arg (nonos-mk/capsule.mk), the sysroot spec
# names it as a post-link object, which rustc finds in the target lib/.
RT = "nonos_rt.o"
KINDS = ("dynamic-nopic-exe", "dynamic-pic-exe", "static-nopic-exe", "static-pic-exe")
# Built as a capsule builds std, with the bitcode kept of each rlib, as Rust
# std ships it: a crate built with lto = true (every capsule) needs it.
RUSTFLAGS = "-Zunstable-options -Cembed-bitcode=yes"
BUILD_STD = ["-Zbuild-std=std,panic_abort", "-Zbuild-std-features=compiler-builtins-mem"]
SEED = "sysroot_seed"
PAL = "toolchain/nonos-std/sys/pal/nonos/mod.rs"


def spec(root):
    """The spec of the target as the sysroot carries it."""
    out = json.loads((Path(root) / "userland" / f"{TARGET}.json").read_text())
    out["post-link-objects"] = {kind: [RT] for kind in KINDS}
    return out


def channel(root):
    """The nightly rust-toolchain.toml pins, as `nightly-YYYY-MM-DD`."""
    return tomllib.loads((Path(root) / "rust-toolchain.toml").read_text())["toolchain"]["channel"]


def layer_current(root, env):
    """Whether the toolchain rust-src carries the std platform layer of this tree."""
    got = subprocess.run(["rustc", "--print", "sysroot"], env=env, capture_output=True, text=True, check=True)
    theirs = Path(got.stdout.strip()) / "lib/rustlib/src/rust/library/std/src/sys/pal/nonos/mod.rs"
    return theirs.is_file() and theirs.read_bytes() == (Path(root) / PAL).read_bytes()


def kept(names):
    """The rlibs the sysroot carries: every one the build made but those of the seed."""
    return sorted(n for n in names if n.startswith("lib") and n.endswith(".rlib")
                  and not n.startswith(f"lib{SEED}-") and n != f"lib{SEED}.rlib")


def build(out, rt, root, run=subprocess.run):
    """Write OUT/lib/rustlib/TARGET/{target.json, lib/}; the rlibs' names."""
    root, rt = Path(root).resolve(), Path(rt).resolve()
    if not rt.is_file():
        raise SystemExit(f"nonos_rust_sysroot: no {rt}; make builds it (NONOS_RT_OBJ, mk/20-build.mk)")
    env = {**os.environ, "RUSTUP_TOOLCHAIN": channel(root)}
    if not layer_current(root, env):
        raise SystemExit("nonos_rust_sysroot: the toolchain's rust-src lacks this tree's std "
                         "platform layer; run from the flake's shell (nix develop)")
    with tempfile.TemporaryDirectory() as t:
        t = Path(t)
        (t / "targets").mkdir()
        (t / "targets" / f"{TARGET}.json").write_text(json.dumps(spec(root), indent=2) + "\n")
        (t / "seed/src").mkdir(parents=True)
        (t / "seed/src/lib.rs").write_text("")
        (t / "seed/Cargo.toml").write_text(
            f'[package]\nname = "{SEED}"\nversion = "0.1.0"\nedition = "2021"\n\n'
            '[profile.release]\npanic = "abort"\n')
        env.update(RUST_TARGET_PATH=str(t / "targets"), RUSTFLAGS=RUSTFLAGS,
                   CARGO_TARGET_DIR=str(t / "target"))
        run(["cargo", "build", "--release", "--target", TARGET, *BUILD_STD], cwd=t / "seed", env=env, check=True)
        deps = t / "target" / TARGET / "release" / "deps"
        names = kept(os.listdir(deps))
        if not any(n.startswith("libstd-") for n in names):
            raise SystemExit(f"nonos_rust_sysroot: the build left no std in {deps}")
        place = Path(out) / "lib" / "rustlib" / TARGET
        shutil.rmtree(place, ignore_errors=True)
        (place / "lib").mkdir(parents=True)
        for n in names:
            shutil.copyfile(deps / n, place / "lib" / n)
        shutil.copyfile(rt, place / "lib" / RT)
        (place / "target.json").write_text((t / "targets" / f"{TARGET}.json").read_text())
    return names
