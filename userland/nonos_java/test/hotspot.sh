#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The HotSpot sources of patches 0010 and 0011 for the Zero VM, on this
# Linux host, without building the JDK:
#   userland/nonos_java/test/hotspot.sh WORK LIBFFI BOOT
# LIBFFI is the OUT of libffi.sh (include/ffi.h); BOOT is where the pinned
# boot JDK is unpacked, for the jvmti.h the build generates from the same
# release line. The pinned source is held to its sha256 and patched with
# the series as build.sh patches it, then:
# 1. every HotSpot file the series changes, and every file that includes a
#    header it changes or reads USE_POLL_BIT_ONLY or uses_stack_guard_pages,
#    parses with g++ for the Zero variant (FLAGS: the defines of a Zero
#    build on x86_64, with no JFR, JVMCI or ZGC, as configure gives Zero);
# 2. each program of hotspot/ is built against the patched headers and
#    passes, and fails with its part of patch 0011 taken back out.
# OopStorage (patch 0011) and the code cache (patch 0010) are parsed only:
# they run only inside a started VM. A prediction, not a run on NONOS.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
[ $# -eq 3 ] || { echo "usage: hotspot.sh WORK LIBFFI BOOT" >&2; exit 2; }
mkdir -p "$1"
WORK="$(cd "$1" && pwd)"
FFI="$(cd "$2/include" && pwd)"
CACHE="${NONOS_SRC_CACHE:-$ROOT/target/src-cache}"
fail() { echo "hotspot.sh: $*" >&2; exit 1; }
BOOTJDK="$(cd "$ROOT/tools" && python3 -m nonos_java bootjdk "$3" --cache "$CACHE")"
read -r TARBALL NAME < <(cd "$ROOT/tools" && python3 -c '
import sys
from nonos_rust_musl.tree import fetch
from nonos_java import pins
print(fetch(sys.argv[1], pins.SRC_TARBALL, pins.SRC_URL, pins.SRC_SHA256), pins.SRC_NAME)' "$CACHE")
mapfile -t CHANGED < <(cd "$ROOT/tools" && python3 -c 'from nonos_java import series; print("\n".join(series.changed(series.PATCHES)))')
rm -rf "$WORK/tree" "$WORK/gen" "$WORK/obj"
mkdir -p "$WORK/tree" "$WORK/gen/jvmtifiles" "$WORK/gen/jfrfiles" "$WORK/obj"
DIRS=(src/hotspot src/java.base/share/native/include src/java.base/unix/native/include
	src/java.base/share/native/libjimage make/src/classes/build/tools/jfr)
mapfile -t OTHERS < <(printf '%s\n' "${CHANGED[@]}" | grep -vE '^src/(hotspot|java.base/share/native/libjimage)/')
tar -xJf "$TARBALL" -C "$WORK/tree" "${DIRS[@]/#/$NAME/}" "${OTHERS[@]/#/$NAME/}"
TREE="$WORK/tree/$NAME"
(cd "$ROOT/tools" && python3 -c '
import sys
from nonos_java import apply, series
apply.apply(sys.argv[1], series.PATCHES)' "$TREE") || fail "the series does not apply"
cp "$BOOTJDK/include/jvmti.h" "$WORK/gen/jvmtifiles/"
cp "$BOOTJDK/include/classfile_constants.h" "$WORK/gen/"
H="$TREE/src/hotspot"
# The JFR event headers, which jfr/jfrEvents.hpp includes with JFR off too,
# made as make/hotspot/gensrc/GensrcJfr.gmk makes them.
unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS JDK_JAVA_OPTIONS
"$BOOTJDK/bin/java" "$TREE/make/src/classes/build/tools/jfr/GenerateJfrFiles.java" --mode headers \
	--xml "$H/share/jfr/metadata/metadata.xml" --xsd "$H/share/jfr/metadata/metadata.xsd" \
	--output "$WORK/gen/jfrfiles" > "$WORK/jfr.log" 2>&1 || { cat "$WORK/jfr.log" >&2; fail "no JFR headers"; }
FLAGS=(-std=c++17 -fno-exceptions -fno-rtti -w -DLINUX -D_GNU_SOURCE -D_REENTRANT -DAMD64 -D_LP64=1
	-DZERO '-DZERO_LIBARCH="amd64"' '-DHOTSPOT_LIB_ARCH="amd64"' '-DHOTSPOT_VM_DISTRO="OpenJDK"' -DPRODUCT
	-DTARGET_COMPILER_gcc -DINCLUDE_SUFFIX_OS=_linux -DINCLUDE_SUFFIX_CPU=_zero -DINCLUDE_SUFFIX_COMPILER=_gcc
	-DINCLUDE_JFR=0 -DINCLUDE_JVMCI=0 -DINCLUDE_ZGC=0 -DINCLUDE_COMPILER1=0 -DINCLUDE_COMPILER2=0)
INCLUDES=(-I"$H/share" -I"$H/os/linux" -I"$H/os/posix" -I"$H/cpu/zero" -I"$H/os_cpu/linux_zero"
	-I"$H/share/include" -I"$H/os/posix/include" -I"$WORK/gen" -I"$FFI"
	-I"$TREE/src/java.base/share/native/include" -I"$TREE/src/java.base/unix/native/include"
	-I"$TREE/src/java.base/share/native/libjimage")

# 1. What the series touches, and what reads it, parses for Zero.
mapfile -t ADDED < <(cd "$ROOT/tools" && python3 -c '
from nonos_java.series import parts, series
for _, text in series():
    for path, _, added in parts(text):
        if added:
            print(path)')
files=()
for f in "${CHANGED[@]}" "${ADDED[@]}"; do
	case "$f" in
	src/hotspot/*.cpp) files+=("$H/${f#src/hotspot/}") ;;
	esac
done
SCOPE=("$H/share" "$H/os/linux" "$H/os/posix" "$H/cpu/zero" "$H/os_cpu/linux_zero")
NOT_ZERO='/gc/z/|/jfr/|/jvmci/|/opto/|/c1/|/adlc/'
# The headers whose inline code changed. oopStorage.hpp gains a private
# declaration only; os_linux.inline.hpp and globalDefinitions_zero.hpp
# reach every file, so their readers are found by name below.
for h in runtime/safefetch.hpp memory/guardedMemory.hpp gc/shared/oopStorage.inline.hpp; do
	mapfile -t -O "${#files[@]}" files < <(grep -rlF "#include \"$h\"" --include='*.cpp' "${SCOPE[@]}" | grep -vE "$NOT_ZERO" || true)
done
mapfile -t -O "${#files[@]}" files < <(grep -rlE 'USE_POLL_BIT_ONLY|uses_stack_guard_pages' --include='*.cpp' "${SCOPE[@]}" |
	grep -vE "$NOT_ZERO")
mapfile -t files < <(printf '%s\n' "${files[@]}" | sort -u)
for f in "${files[@]}"; do
	g++ "${FLAGS[@]}" "${INCLUDES[@]}" -fsyntax-only "$f" 2> "$WORK/parse.log" ||
		{ head -20 "$WORK/parse.log" >&2; fail "${f#$H/} does not parse for Zero"; }
done

# 2. The programs of hotspot/, built in front of OVERLAY (headers taken back out).
probe() { # NAME OVERLAY: the status of hotspot/NAME.cpp
	g++ "${FLAGS[@]}" -O1 -I"$2" "${INCLUDES[@]}" "$HERE/hotspot/$1.cpp" -o "$WORK/obj/$1" &&
		"$WORK/obj/$1"
}
passed=0
for p in safefetch stack poll guarded; do
	probe "$p" "$WORK/gen" > "$WORK/$p.log" 2>&1 || { cat "$WORK/$p.log" >&2; fail "$p fails"; }
	passed=$((passed + $(grep -c '^PASS' "$WORK/$p.log")))
done
revert() { # NAME HEADER PYTHON-EXPRESSION-ON-s: NAME must fail with HEADER changed so
	local dir="$WORK/revert-$1"
	mkdir -p "$dir/$(dirname "$2")"
	python3 -c "import sys; s = open(sys.argv[1]).read(); t = $3; assert t != s; open(sys.argv[2], 'w').write(t)" \
		"$(find "$H" -path "*/$2" | head -1)" "$dir/$2"
	if probe "$1" "$dir" > "$WORK/revert-$1.log" 2>&1; then fail "$1 passes with its part of patch 0011 out"; fi
}
revert safefetch runtime/safefetch.hpp 's.replace("#ifdef ZERO\n  return errValue;", "#if 0\n  return errValue;")'
revert stack os_linux.inline.hpp 's.replace("uses_stack_guard_pages() {\n  return false;", "uses_stack_guard_pages() {\n  return true;")'
revert poll globalDefinitions_zero.hpp 's.replace("#define USE_POLL_BIT_ONLY true\n", "")'
revert guarded memory/guardedMemory.hpp 's.replace("      // NONOS: read directly.", "      if (!os::is_readable_range((const void*) _guard, (const void*) (_guard + GUARD_SIZE))) {\n        return false;\n      }\n      // NONOS: read directly.")'
echo "hotspot: ${#files[@]} files parse for Zero; $passed checks of 4 programs pass, and each fails with its part of patch 0011 out"
