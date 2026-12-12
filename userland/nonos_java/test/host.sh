#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Everything of userland/nonos_java that is checked without building the JDK:
#   userland/nonos_java/test/host.sh WORK
# 1. the tools/nonos_java suite (pins, unpack, zlib, patch series, tier 1);
# 2. bash -n over every script here;
# 3. the patch series applied with no fuzz to the files it changes of the
#    pinned source, fetched into NONOS_SRC_CACHE and held to its sha256
#    (python3 -m nonos_java.apply);
# 4. the tier 1 list is the one the pinned source gives (nonos_java.tier1);
# 5. ProgramSymbols of patch 0003 on this host (symbols.sh);
# 6. check-native.sh on a made build tree (check-native-test.sh), with the
#    NONOS C library NONOS_MUSL names, built under WORK when it names none;
# 7. libffi.sh: the pinned libffi built on that C library, every member of
#    libffi.a free of traps;
# 8. the commit of patch 0004 over that C library (memory.sh);
# 9. the options of vm.options read from an image by the VM of the boot
#    JDK (options.sh);
# 10. the HotSpot files of patches 0010 and 0011 parsed for Zero, and the
#    programs of hotspot/ over patch 0011, each caught with its part out
#    (hotspot.sh).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
[ $# -eq 1 ] || { echo "usage: host.sh WORK" >&2; exit 2; }
mkdir -p "$1"
WORK="$(cd "$1" && pwd)"
CACHE="$(mkdir -p "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}" && cd "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}" && pwd)"
fail() { echo "nonos_java host: $*" >&2; exit 1; }

(cd "$ROOT" && python3 -m unittest discover -s tools/nonos_java -t tools -p 'test_*.py') > "$WORK/unit.log" 2>&1 ||
	{ tail -20 "$WORK/unit.log" >&2; fail "the tools/nonos_java suite fails"; }
unit="$(sed -n 's/^Ran \([0-9]*\) tests.*/\1/p' "$WORK/unit.log")"
scripts=0
while read -r f; do
	bash -n "$f" || fail "$f does not parse"
	scripts=$((scripts + 1))
done < <(find "$HERE/.." -name '*.sh' | sort)
applied="$(cd "$ROOT/tools" && python3 -m nonos_java.apply --cache "$CACHE")" || fail "the series does not apply"
(cd "$ROOT/tools" && python3 -m nonos_java.tier1 --cache "$CACHE") > "$WORK/jtreg-tier1.txt"
diff -u "$HERE/jtreg-tier1.txt" "$WORK/jtreg-tier1.txt" || fail "jtreg-tier1.txt is not what the pinned source gives"
symbols="$(bash "$HERE/symbols.sh" "$WORK/symbols")" || fail "ProgramSymbols: $symbols"
MUSL="${NONOS_MUSL:-$WORK/nonos_musl}"
if [ ! -x "$MUSL/nonos-cc" ]; then
	bash "$ROOT/userland/nonos_musl/build.sh" "$MUSL" > "$WORK/nonos_musl.log" 2>&1 ||
		{ tail -20 "$WORK/nonos_musl.log" >&2; fail "the NONOS C library did not build"; }
fi
bash "$HERE/check-native-test.sh" "$MUSL" "$WORK/check-native" > "$WORK/check-native.log" ||
	fail "check-native.sh does not hold: $(cat "$WORK/check-native.log")"
libffi="$(bash "$HERE/../libffi.sh" "$WORK/libffi" "$MUSL" "$CACHE")" || fail "libffi.sh: $libffi"
memory="$(bash "$HERE/memory.sh" "$WORK/memory")" || fail "memory.sh: $memory"
options="$(NONOS_SRC_CACHE="$CACHE" bash "$HERE/options.sh" "$WORK/options")" || fail "options.sh: $options"
hotspot="$(NONOS_SRC_CACHE="$CACHE" bash "$HERE/hotspot.sh" "$WORK/hotspot" "$WORK/libffi" "$WORK/options/boot")" ||
	fail "hotspot.sh: $hotspot"
echo "nonos_java host: $unit unit tests pass; $scripts scripts parse; ${applied#nonos_java: };" \
	"jtreg-tier1.txt current; ProgramSymbols ${symbols#symbols: }; $(cat "$WORK/check-native.log");" \
	"${libffi#libffi.sh: }; $memory; $options; $hotspot"
