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

"""The packages drive of --rust-drive: the Rust toolchain and the wheel of pip
for /pkg, signed with the throwaway anchor of the copy."""

from . import paths


def rust_drive(img):
    """The drive made beside the copy, and how to boot `img` with it."""
    import nonos_dev_drive
    from nonos_rust_musl import pins as rust_pins
    root, tree = paths.ROOT, paths.TREE
    sysroot = str(tree / nonos_dev_drive.RUST_TREE)
    paths.sh("python3", "-m", "nonos_rust_musl", sysroot, "--cache", str(root / "target/src-cache"),
             cwd=tree / "tools")
    cpython = paths.sh("nix", "build", ".#upstream-cpython", "--out-link", paths.gcroot("upstream-cpython"),
                       "--print-out-paths", capture=True)
    extra = nonos_dev_drive.adds(cpython)
    for cmd in nonos_dev_drive.commands(tree, sysroot, f"rust musl nightly-{rust_pins.NIGHTLY}", extra):
        paths.sh(*cmd)
    drive = (tree / nonos_dev_drive.IMAGE).relative_to(root)
    print(f"\nnonos-dev-image: {drive}, the Rust toolchain and pip's wheel for /pkg")
    print(f"  boot with it: nix run .#qemu -- --image {img.relative_to(root)} --package-drive {drive}")
