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
"""The Rust toolchain a packages drive carries for /pkg (A2.2): rustc, cargo
and rust-std hosted on x86_64-unknown-linux-musl, the nightly
rust-toolchain.toml pins, laid out as one tree, with the loader of musl and
libgcc_s beside them under lib/. Every program that the loader of names musl is
pointed at /pkg/lib/ld-musl.so, so the Linux personality runs it from the
drive with nothing outside /pkg assumed. Each download is held to its
sha256 (pins.py)."""
