#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# CPython for NONOS, checked on the build machine without running it, so
# for x86_64 and aarch64 alike:
#   userland/nonos_cpython/test/check-native.sh [nonos_cpython-out [arch]]
# arch is x86_64 (the default, target/nonos_cpython) or aarch64
# (target/nonos_cpython-aarch64); build.sh comes first. The interpreter as
# it was linked (build/python, with its symbols) is a static PIE for that
# machine with no loader and only relative relocations, whose every trap
# into the kernel is in a function of the NONOS C library; bin/cpython is
# that program stripped with its pin table added (adr/0008) and nothing else; the libraries its modules link
# (deps/lib) hold no trap of their own; time.tzset is built in; the
# interpreter dispatches through computed gotos; and a C file that traps by
# itself is refused. Running the interpreter needs a booted image.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_cpython test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_cpython$SUFFIX}" && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
CHECK="$ROOT/tools/nonos-native-check"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_cpython test: $*" >&2; exit 1; }

EXE="$OUT/build/python.exe"
[ -f "$EXE" ] || EXE="$OUT/build/python"
bash "$CHECK" program "$ARCH" "$EXE" "$MUSL" --pins "$WORK/pins" > "$WORK/python.log" || fail "the interpreter is not native"
llvm-strip -o "$WORK/cpython" "$EXE"
bash "$CHECK" pins "$ARCH" "$WORK/cpython" "$WORK/pins" > /dev/null || fail "the pin table of the interpreter is refused"
cmp -s "$WORK/cpython" "$OUT/bin/cpython" || fail "$OUT/bin/cpython is not $EXE stripped and pinned"

LIBS=()
for lib in libz libsqlite3 libffi liblzma libbz2 libzstd libssl libcrypto; do
	[ -f "$OUT/deps/lib/$lib.a" ] || fail "no $OUT/deps/lib/$lib.a"
	LIBS+=("$OUT/deps/lib/$lib.a")
done
bash "$CHECK" objects "$ARCH" "${LIBS[@]}" > "$WORK/libs.log" || fail "a library traps by itself"

# Answers of config.site that a cross build would otherwise get wrong.
grep -qx '#define HAVE_WORKING_TZSET 1' "$OUT/build/pyconfig.h" || fail "time.tzset is left out (config.site)"
grep -qx '#define HAVE_COMPUTED_GOTOS 1' "$OUT/build/pyconfig.h" || fail "the interpreter dispatches without computed gotos (config.site)"

bash "$CHECK" refuses "$ARCH" "$MUSL" > "$WORK/refuses.log" || fail "a trapping file was not refused"
echo "nonos_cpython test $ARCH: $(sed 's/^[^:]*: [^:]*: //' "$WORK/python.log");" \
	"${#LIBS[@]} libraries hold no trap; trap fixture refused"
