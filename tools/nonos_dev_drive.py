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
"""The toolchain drive of the development image (nonos-dev-image --rust-drive):
the musl-hosted Rust toolchain tree (tools/nonos_rust_musl, made in the copy
at RUST_TREE) packed as a packages drive, with the wheel of pip at python/wheels
(The offline pip of CPython reads it at /pkg/python/wheels), signed with the
the throwaway trust anchor of copy, so a development kernel keeps it and the vfs
mounts it at /pkg. Every key read is that of the copy, under target/dev/tree/.keys,
never the checkout .keys."""

from pathlib import Path

PACKER = "tools/nonos-drive-pack"
IMAGE = "target/dev/pkg-rust.img"
RUST_TREE = "target/dev/rust-musl"


def adds(cpython: str):
    """The --add words of the packer for the wheel of pip from CPython build `cpython`."""
    wheels = sorted(Path(cpython).glob("lib/python3.*/wheels/pip-*-py3-none-any.whl"))
    if len(wheels) != 1:
        raise SystemExit(f"{cpython}: {len(wheels)} pip wheels, not one")
    return ["--add", f"python/wheels/{wheels[0].name}={wheels[0]}"]


def commands(tree: Path, sysroot: str, label: str, extra=()):
    """The build of the packer, then the pack and sign, each run in `tree`."""
    tree = tree.resolve()
    ed = tree / ".keys/nonos_trust_anchor_ed25519.seed"
    ml = tree / ".keys/nonos_trust_anchor_mldsa65.seed"
    for key in (ed, ml):
        if tree not in key.resolve().parents:
            raise SystemExit(f"{key}: a key outside the copy; the drive is signed with the copy's alone")
    return [
        ["cargo", "build", "--release", "--manifest-path", f"{PACKER}/Cargo.toml"],
        [str(tree / PACKER / "target/release/nonos-drive-pack"), sysroot, str(tree / IMAGE),
         "--label", label[:32], "--serial", "1",
         "--sign-ed25519", str(ed), "--sign-mldsa65", str(ml), *extra],
    ]
