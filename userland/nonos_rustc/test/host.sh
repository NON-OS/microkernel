#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of rustc-test: the same program (drive/), built on
# the build machine by the pinned nightly against its rustc_driver, runs the
# same steps on the same pack, for the host target as a static PIE of glibc,
# with the cargo of that nightly. Its records are what a booted run is held
# to (rustc-test.expected, python3 -m nonos_libc_compare --suite rustc).
#
#   userland/nonos_rustc/test/host.sh OUT [N]
#
# The run is OUT/run, made by the runner with one exclusive create and
# removed at its end, so an OUT/run already there ends the run with exit 2
# and nothing written.
# It needs the rustc-dev component of the nightly, or RUSTC_DEV_LIB naming a
# directory that holds its rmeta files; NONOS_SRC_CACHE is where the pinned
# crate is fetched (default target/src-cache).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
mkdir -p "${1:?usage: host.sh OUT [N]}"
OUT="$(cd "$1" && pwd)"
shift
py() { (cd "$ROOT/tools" && python3 -m "$@"); }
date="$(cd "$ROOT/tools" && python3 -c 'from nonos_rustc import pins; print(pins.RUST_DATE)')"
export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-nightly-$date}"
SR="$(rustc --print sysroot)"
HOST="$(rustc -vV | sed -n 's/^host: //p')"
DEV="${RUSTC_DEV_LIB:-$SR/lib/rustlib/$HOST/lib}"
ls "$DEV"/librustc_interface-*.rmeta > /dev/null 2>&1 \
	|| { echo "host.sh: no rustc-dev in $DEV (rustup component add rustc-dev, or RUSTC_DEV_LIB)" >&2; exit 1; }

# ripgrep with its kept lock and its crates vendored, the tarball held to
# its pin, then the pack of the crate and the test files.
CRATE="$(py nonos_rustc crate "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}" "$OUT/rg" "$ROOT")"
[ -d "$CRATE/vendor" ] || py nonos_rustc vendor "$CRATE" "$OUT/vendor.tar.gz" > /dev/null
py nonos_rustc procmacro "$CRATE" "$HOST"
py nonos_rustc.pack "$OUT/rustc-test.pack" --crate "$CRATE" --test "$HERE"
RUSTC_TEST_PACK="$OUT/rustc-test.pack" rustc --edition 2024 -O -L "$DEV" "$HERE/../drive/main.rs" \
	-o "$OUT/rustc-test"

RUSTC_TEST_WORK="$OUT/run" RUSTC_TEST_TARGET="$HOST" RUSTC_TEST_CARGO=cargo \
	RUSTC_TEST_RUSTFLAGS="-Ctarget-feature=+crt-static" LD_LIBRARY_PATH="$SR/lib" \
	"$OUT/rustc-test" "$@"
