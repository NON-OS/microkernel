#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of rustc-test: the same program (drive/), built on
# the build machine by the pinned nightly against its rustc_driver and the
# cargo of the pinned source with its patches, runs the same steps on the
# same pack, for the host target as a static PIE of glibc. Its records are
# what a booted run is held to (rustc-test.expected, python3 -m
# nonos_libc_compare --suite rustc).
#
#   userland/nonos_rustc/test/host.sh OUT [N]
#
# The run is OUT/run, made by the runner with one exclusive create and
# removed at its end, so an OUT/run already there ends the run with exit 2
# and nothing written.
# It needs the rustc-dev component of the nightly, or RUSTC_DEV_LIB naming a
# directory that holds its rmeta files; NONOS_SRC_CACHE is where the pinned
# source and crate are fetched (default target/src-cache). The source and
# the cargo built from it stay under OUT for the next run.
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

# cargo as a library: the source held to its sha256, the patches of cargo
# that drive/ names applied once per unpacked tree, in order, which is
# unpacked again when any of them changes.
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
CARGO_PATCHES=(0005-rustc-probes-in-process-for-a-host-with-no-children.patch
	0009-build-scripts-by-posix-spawn-for-a-host-with-no-fork.patch
	0010-build-scripts-rooted-at-their-unit-for-a-rooted-host.patch)
PATCHED="$(for p in "${CARGO_PATCHES[@]}"; do cat "$HERE/../patches/$p"; done | sha256sum | cut -c1-64)"
SRC="$(py nonos_rustc src "$CACHE" "$OUT")"
if [ -f "$SRC/.nonos-cargo-patched" ] && [ "$(cat "$SRC/.nonos-cargo-patched")" != "$PATCHED" ]; then
	rm -rf "$SRC"
	SRC="$(py nonos_rustc src "$CACHE" "$OUT")"
fi
if [ ! -f "$SRC/.nonos-cargo-patched" ]; then
	for p in "${CARGO_PATCHES[@]}"; do patch -d "$SRC" -p1 -f -F 0 < "$HERE/../patches/$p" > /dev/null; done
	echo "$PATCHED" > "$SRC/.nonos-cargo-patched"
fi
(cd "$SRC" && cargo build --manifest-path src/tools/cargo/Cargo.toml --lib --offline --locked --release \
	--target-dir "$OUT/cargo") > "$OUT/cargo.log" 2>&1 || { tail -20 "$OUT/cargo.log"; exit 1; }
# A build left in OUT can hold two rlibs of a crate (one per feature set),
# so each --extern is the one libcargo names by its file hash.
DEPS="$OUT/cargo/release/deps" LIB="$OUT/cargo/release/libcargo.rlib"
UTIL="$(py nonos_rustc dep "$DEPS" "$LIB" cargo_util)"
GZ="$(py nonos_rustc dep "$DEPS" "$LIB" flate2)"

# ripgrep with its kept lock and its crates vendored, the tarball held to
# its pin, then the pack of the crate and the test files.
CRATE="$(py nonos_rustc crate "$CACHE" "$OUT/rg" "$ROOT")"
[ -d "$CRATE/vendor" ] || py nonos_rustc vendor "$CRATE" "$OUT/vendor.tar.gz" > /dev/null
py nonos_rustc procmacro "$CRATE" "$HOST"
py nonos_rustc.pack "$OUT/rustc-test.pack" --crate "$CRATE" --test "$HERE"
RUSTC_TEST_PACK="$OUT/rustc-test.pack" rustc --edition 2024 -O -L "$DEV" "$HERE/../drive/main.rs" \
	--extern cargo="$LIB" --extern cargo_util="$UTIL" --extern flate2="$GZ" \
	-L "dependency=$DEPS" -o "$OUT/rustc-test"

# rustc and cargo first on PATH, each a program that leaves a mark and
# fails: cargo, its probes and each compile run in rustc-test, so the run
# fails if a mark is left.
MARK="$OUT/mark"
rm -rf "$MARK" && mkdir "$MARK"
for p in rustc cargo; do printf '#!/bin/sh\necho "$0" >> "%s/started"\nexit 1\n' "$MARK" > "$MARK/$p"; done
chmod 755 "$MARK/rustc" "$MARK/cargo"
rc=0
PATH="$MARK:$PATH" RUSTC_TEST_WORK="$OUT/run" RUSTC_TEST_TARGET="$HOST" \
	RUSTC_TEST_RUSTFLAGS="-Ctarget-feature=+crt-static" LD_LIBRARY_PATH="$SR/lib" "$OUT/rustc-test" "$@" || rc=$?
[ ! -e "$MARK/started" ] || { echo "host.sh: started $(sort -u "$MARK/started" | tr '\n' ' ')" >&2; exit 1; }
exit "$rc"
