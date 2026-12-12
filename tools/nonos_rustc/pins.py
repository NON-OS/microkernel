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
"""What userland/nonos_rustc builds from, each held to the sha256 pinned
here.

The Rust source is the rustc-src tarball of the nightly rust-toolchain.toml
pins, the commit of the toolchain every capsule is built with, so the std of
toolchain/nonos-std applies to it as it does to the rust-src of that
toolchain. ripgrep is the crate tools/nix/sources.txt pins, built against
the lock tools/nix/locks keeps; its crates are vendored from that lock and
carried as one tarball whose sha256 is VENDOR_SHA256."""

RUST_DATE = "2026-01-16"
RUST_COMMIT = "22c74ba91873dd013479f86eac3e9ea10593bff9"
RUSTC_SRC = "rustc-nightly-src"
RUSTC_SRC_TARBALL = f"{RUSTC_SRC}.tar.xz"
RUSTC_SRC_URL = f"https://static.rust-lang.org/dist/{RUST_DATE}/{RUSTC_SRC_TARBALL}"
RUSTC_SRC_SHA256 = "f64183caba1331db5513f2134cc4707025ab25e3efe6594b246c462ec31081ca"
# Trees of the tarball no step of the build reads: the test suites, the GCC
# back end and the LLVM projects rustc does not build. src/doc stays: the
# dist step of the rustc image reads the man pages of src/doc/man.
RUSTC_SRC_SKIP = ("tests", "src/gcc", "src/llvm-project/clang",
                  "src/llvm-project/clang-tools-extra", "src/llvm-project/lldb",
                  "src/llvm-project/mlir", "src/llvm-project/flang", "src/llvm-project/polly",
                  "src/llvm-project/llvm/test", "src/llvm-project/llvm/unittests",
                  "src/llvm-project/lld/test")

# The triple rustc and cargo run as on NONOS: the musl ABI, linked with the
# NONOS C library (README.md), and the NONOS user target they build for.
HOST = "x86_64-unknown-linux-musl"
TARGET = "x86_64-nonos-user"
BUILD = "x86_64-unknown-linux-gnu"
# The newest entry of src/bootstrap/src/utils/change_tracker.rs at RUST_COMMIT.
CHANGE_ID = 149354

RIPGREP_VERSION = "15.2.0"
RIPGREP_CRATE = f"ripgrep-{RIPGREP_VERSION}.crate"
RIPGREP_URL = f"https://static.crates.io/crates/ripgrep/{RIPGREP_CRATE}"
RIPGREP_SHA256 = "a30750b6d0743bfdd2656ebbaf4555aa278c43144b84bc389bcbfa399485ec71"
RIPGREP_LOCK = f"tools/nix/locks/ripgrep-{RIPGREP_VERSION}.Cargo.lock"
# The tarball vendor.py writes of `cargo vendor --locked --versioned-dirs`
# for that crate and lock (names sorted, times, owners and modes fixed).
VENDOR_SHA256 = "56e75ecd36501f284a3d782920eb3fd8d65ec01246fc54c320381169d2648b76"
VENDOR_TARBALL = f"ripgrep-{RIPGREP_VERSION}-vendor.tar.gz"


def toolchain_env(environ):
    """`environ` with RUSTUP_TOOLCHAIN the pinned nightly, unless it names
    one already: cargo of another toolchain reads a .json target only with
    -Zjson-target-spec, and vendors in another form."""
    return dict(environ, RUSTUP_TOOLCHAIN=environ.get("RUSTUP_TOOLCHAIN", f"nightly-{RUST_DATE}"))
