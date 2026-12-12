#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# java-test, the program of userland/capsule_java_test, and the pack it
# places, made from the JDK userland/nonos_java/build.sh made in OUT:
#   bash userland/nonos_java/suite/build.sh [out-dir]
# The cases (python3 -m nonos_java.jtreg, classes.sh), the image of the
# modules they need linked from OUT/jmods (jlink.sh), and the pack of both
# (python3 -m nonos_java.pack), with the jars of kotlin-test when
# NONOS_KOTLIN_IMAGE names OUT/image of userland/nonos_kotlin/build.sh.
# runner.c, compiled by nonos-cc, takes the place of the main of the static
# launcher, linked again by the command that linked it
# (python3 -m nonos_java.relink); the program is kept only as a static PIE
# with no loader named, relative relocations alone and every trap a
# function of the NONOS C library (tools/nonos-native-check), and only
# within the 16 MiB the kernel loads. Output: OUT/bin/java-test and
# OUT/share/java-test.pack.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_java}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
fail() { echo "nonos_java suite: $*" >&2; exit 1; }
LAUNCHER="$OUT/build/support/static-native/launcher"
[ -f "$LAUNCHER/java" ] && [ -f "$OUT/jmods/java.base.jmod" ] ||
	fail "no static launcher or jmods under $OUT: run userland/nonos_java/build.sh first"
BOOT="$(cd "$ROOT/tools" && python3 -m nonos_java bootjdk "$OUT/bootjdk" --cache "$CACHE")"
T="$OUT/java-test"
rm -rf "$T"
mkdir -p "$T" "$OUT/bin" "$OUT/share"

(cd "$ROOT/tools" && python3 -m nonos_java.jtreg "$T/tree" --cache "$CACHE") > /dev/null
bash "$HERE/classes.sh" "$BOOT" "$T/tree" "$T/suite" > /dev/null
bash "$HERE/jlink.sh" "$BOOT" "$OUT/jmods" "$T/jdk" > /dev/null
packed="$(cd "$ROOT/tools" && python3 -m nonos_java.pack "$T/java-test.pack" --jdk "$T/jdk" --suite "$T/suite" \
	${NONOS_KOTLIN_IMAGE:+--kotlin "$NONOS_KOTLIN_IMAGE"})" || fail "the pack was not made"

"$MUSL/nonos-cc" -c -O2 -Wall -Werror -I "$ROOT/userland/nonos_ruby/suite" -o "$T/runner.o" "$HERE/runner.c" ||
	fail "runner.c does not compile"
(cd "$ROOT/tools" && python3 -m nonos_java.relink "$LAUNCHER" "$T/runner.o" "$T/java-test") > "$T/relink.log" 2>&1 ||
	{ tail -20 "$T/relink.log" >&2; fail "the launcher did not link again with runner.c"; }
bash "$ROOT/tools/nonos-native-check" program x86_64 "$T/java-test" "$MUSL" > "$T/native" ||
	fail "java-test is refused: it is not a program of the NONOS C library alone"
# The kernel loads no program image over 16 MiB (ELF_MAX in
# src/syscall/microkernel/capsule_load/bounds.rs): a larger one is refused
# here, not at the spawn on a booted image.
size="$(wc -c < "$T/java-test")"
[ "$size" -le $((16 * 1024 * 1024)) ] || fail "java-test is $size bytes, over the 16 MiB the kernel loads"
install -m 0755 "$T/java-test" "$OUT/bin/java-test"
install -m 0644 "$T/java-test.pack" "$OUT/share/java-test.pack"
echo "nonos_java suite: $OUT/bin/java-test, $size bytes; $(cat "$T/native");" \
	"$OUT/share/java-test.pack, $(wc -c < "$T/java-test.pack") bytes (${packed#nonos_java.pack: })"
