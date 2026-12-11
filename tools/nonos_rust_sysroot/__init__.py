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
"""The x86_64-nonos-user sysroot a packages drive carries beside the
toolchain (A2.2, O-R12): std and the crates under it, built ahead of time
from this tree std (toolchain/nonos-std) by the pinned nightly, the std
startup object, and the spec of the target, under lib/rustlib/x86_64-nonos-user/.
Merged into the toolchain tree (tools/nonos_rust_musl), /pkg/bin/rustc finds
std for the NONOS target in its own sysroot, with no -Zbuild-std, and links
with rust-lld as the build of a capsule does."""
