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
"""Pack the musl-hosted Rust toolchain, native target sysroot and Python wheels.

The development kernel mounts the signed drive at /pkg. The packer uses
only the disposable development keys under target/dev/tree/.keys.
"""

from pathlib import Path

PACKER = "tools/nonos-drive-pack"
IMAGE = "target/dev/pkg-rust.img"
RUST_TREE = "target/dev/rust-musl"
RUST_STARTUP = "target/dev/rust-startup"


def adds(cpython: str):
    """The --add words of the packer for the wheelhouse of CPython build
    `cpython`: the wheel of pip, which pip.pth names, the wheels beside it,
    and the zip of the test suite, which nonos_regrtest.py reads there."""
    wheels = sorted(Path(cpython).glob("lib/python3.*/wheels/*.whl"))
    pips = [w for w in wheels if w.name.startswith("pip-") and w.name.endswith("-py3-none-any.whl")]
    if len(pips) != 1:
        raise SystemExit(f"{cpython}: {len(pips)} pip wheels, not one")
    suites = sorted(Path(cpython).glob("lib/python3*-tests.zip"))
    if len(suites) != 1:
        raise SystemExit(f"{cpython}: {len(suites)} zips of the test suite, not one")
    return [word for w in wheels for word in ("--add", f"python/wheels/{w.name}={w}")] + \
        ["--add", f"python/{suites[0].name}={suites[0]}"]


def commands(tree: Path, sysroot: str, label: str, extra=()):
    """Lay out the native Rust target before packing and signing in `tree`."""
    tree = tree.resolve()
    ed = tree / ".keys/nonos_trust_anchor_ed25519.seed"
    ml = tree / ".keys/nonos_trust_anchor_mldsa65.seed"
    for key in (ed, ml):
        if tree not in key.resolve().parents:
            raise SystemExit(f"{key}: a key outside the copy; the drive is signed with the copy's alone")
    startup = tree / RUST_STARTUP
    packer = tree / PACKER
    return [
        ["nix", "build", ".#nonos-rt", "--out-link", str(startup)],
        ["nix", "develop", "--command", "python3", "-m", "tools.nonos_rust_sysroot",
         sysroot, "--rt", str(startup / "nonos_rt.o")],
        ["nix", "develop", "--command", "cargo", "build", "--release",
         "--manifest-path", str(packer / "Cargo.toml"), "--target-dir", str(packer / "target")],
        [str(packer / "target/release/nonos-drive-pack"), sysroot, str(tree / IMAGE),
         "--label", label[:32], "--serial", "1",
         "--sign-ed25519", str(ed), "--sign-mldsa65", str(ml), *extra],
    ]
