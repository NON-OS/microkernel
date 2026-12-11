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
"""What the tree is made of: name, URL and sha256. The Rust ones match the
.sha256 files static.rust-lang.org publishes beside them; the Alpine ones
are the versions the rust Linux image already takes
(nonos-data/market/images/linux.nonos-image-rust.json), hashed as fetched."""

NIGHTLY = "2026-01-16"
RUST = f"https://static.rust-lang.org/dist/{NIGHTLY}"
ALPINE = "https://dl-cdn.alpinelinux.org/alpine/v3.20/main/x86_64"

# (file, url, sha256, what is taken from it)
PINS = [
    ("rustc-nightly-x86_64-unknown-linux-musl.tar.xz",
     f"{RUST}/rustc-nightly-x86_64-unknown-linux-musl.tar.xz",
     "fa072494b173f188710daaa2fd8510c421bd3826a22a53e134068bc1e3fca44c", "rust"),
    ("cargo-nightly-x86_64-unknown-linux-musl.tar.xz",
     f"{RUST}/cargo-nightly-x86_64-unknown-linux-musl.tar.xz",
     "4675f54204857735589a1709915aea7539a2d6a824dd0c159c3bffe692d1fee8", "rust"),
    ("rust-std-nightly-x86_64-unknown-linux-musl.tar.xz",
     f"{RUST}/rust-std-nightly-x86_64-unknown-linux-musl.tar.xz",
     "fa4613b00ee406dd2bcd25f1cb70491f092abcb18cfa3a3214884659483104a6", "rust"),
    ("musl-1.2.5-r4.apk", f"{ALPINE}/musl-1.2.5-r4.apk",
     "b255cdcf4f64eb301f4dbd40d1fbdc0fcb021613b3f0d124a41eeff62e2bc7d8",
     ("lib/ld-musl-x86_64.so.1", "lib/ld-musl.so")),
    ("libgcc-13.2.1_git20240309-r1.apk", f"{ALPINE}/libgcc-13.2.1_git20240309-r1.apk",
     "f348d99e10b5267566afe6f80861661b08cb5aa43a6d4d1c8f1792b5001d0995",
     ("usr/lib/libgcc_s.so.1", "lib/libgcc_s.so.1")),
]
