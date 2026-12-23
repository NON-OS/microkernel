#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The tokio-test package (userland/upstream-src/tokio-suite) for the build
# machine, the Linux reference, built as NONOS builds it: the same tokio
# and mio of userland/vendor, the same lock, panic=abort, the standard
# library and libtest built from source. socket2 alone is the crates.io
# release the lock names, since the NONOS shim speaks only net.sockets.
#   userland/nonos_tokio/host.sh OUT
# Prints OUT/bin, which holds tokio-test and runner-fixture.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
mkdir -p "$1"
OUT="$(cd "$1" && pwd)"
PKG="$ROOT/userland/upstream-src/tokio-suite"
SRC="$OUT/src"
rm -rf "$SRC"
mkdir -p "$SRC/.cargo" "$OUT/bin"
cp -R "$PKG/Cargo.toml" "$PKG/Cargo.lock" "$PKG/src" "$PKG/tests" "$SRC/"
printf '[patch.crates-io]\nmio = { path = "%s" }\ntokio = { path = "%s" }\n' \
	"$ROOT/userland/vendor/mio" "$ROOT/userland/vendor/tokio" > "$SRC/.cargo/config.toml"
sed -i "s|\.\./\.\./\.\./\.\./\.\./vendor/tokio/tests|$ROOT/userland/vendor/tokio/tests|" "$SRC"/tests/files/*/mod.rs
TOOLCHAIN="$(sed -n 's/^channel = "\(.*\)"/\1/p' "$ROOT/rust-toolchain.toml")"
(cd "$SRC" && RUSTUP_TOOLCHAIN="$TOOLCHAIN" CARGO_TARGET_DIR="$OUT/target" \
	RUSTFLAGS="-Cpanic=abort -Zpanic-abort-tests" \
	cargo test --release --no-run --target x86_64-unknown-linux-gnu \
	-Zbuild-std=std,test,panic_abort --message-format=json > "$OUT/build.json")
python3 - "$OUT/build.json" "$OUT/bin" <<'PY'
import json, shutil, sys
for line in open(sys.argv[1]):
    m = json.loads(line)
    if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]:
        shutil.copy(m["executable"], f"{sys.argv[2]}/{m['target']['name']}")
PY
[ -x "$OUT/bin/tokio-test" ] && [ -x "$OUT/bin/runner-fixture" ] ||
	{ echo "nonos_tokio host: no tokio-test or runner-fixture in $OUT/target" >&2; exit 1; }
echo "$OUT/bin"
