#!/usr/bin/env bash
# Build libc++'s own tests (libcxx/test/std) for NONOS as one program, as
# build-libc-test.sh builds libc-test: tools/nonos_libcxx_tests chooses each
# *.pass.cpp its lit directives admit (and lists the rest with why), each is
# compiled as C++23, its main renamed and every other symbol it defines
# given the test id as a prefix, and userland/nonos_musl/test/runner.c calls them in turn, printing
# RUN/PASS/FAIL/CRASH/SKIP/TIMEOUT lines and a summary. A failed assert fails
# its test and the run goes on (assert_glue.c).
#
#   build-libcxx-test.sh <libcxx source tree> <out-dir> [arch]
# TEST_CXX and TEST_CC default to target/nonos_libcxx/nonos-c++ and
# target/nonos_musl/nonos-cc (userland/nonos_libcxx/build.sh first), or for
# aarch64 the ones in target/nonos_libcxx-aarch64 and nonos_musl-aarch64; the
# Linux baseline sets both to those of the host, with a libc++ of the same release.
# Linked by a nonos-c++, the program is held to tools/nonos-native-check.
# CXX and CC are not read: `nix develop` sets them to the compilers of the host.
# JOBS compiles in parallel; ONLY, a regular expression, keeps the tests
# whose names match it.
set -euo pipefail
LCX="$(cd "$1" && pwd)"
OUT="$(mkdir -p "$2" && cd "$2" && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
# binutils on x86_64 reads only x86 objects: LLVM renames the symbols of another machine.
SUFFIX=""; [ "${3:-x86_64}" = x86_64 ] || { SUFFIX="-$3"; export NM="${NM:-llvm-nm}" OBJCOPY="${OBJCOPY:-llvm-objcopy}"; }
CXX="${TEST_CXX:-$ROOT/target/nonos_libcxx$SUFFIX/nonos-c++}"
CC="${TEST_CC:-$ROOT/target/nonos_musl$SUFFIX/nonos-cc}"
OBJ="$OUT/obj"; rm -rf "$OBJ" "$OUT/libcxx-test"; mkdir -p "$OBJ"
: > "$OUT/build-failures.txt"

(cd "$ROOT/tools" && python3 -m nonos_libcxx_tests "$LCX" "$OUT")
if [ -n "${ONLY:-}" ]; then
	for manifest in tests skips; do
		awk -F '\t' '$1 ~ ENVIRON["ONLY"]' "$OUT/$manifest.txt" > "$OUT/$manifest.only"
	done
	[ -s "$OUT/tests.only" ] || { echo "build-libcxx-test: ONLY matched no runnable test names" >&2; exit 1; }
	mv "$OUT/tests.only" "$OUT/tests.txt"
	mv "$OUT/skips.only" "$OUT/skips.txt"
fi

# The upstream suite enables the experimental library for tests and imports.
source_path_flag="-ffile-prefix-map=$LCX=libcxx"
module_path_flag=""
module="$(awk -F '\t' '$4 == "std.compat" {mode=$4; exit} $4 == "std" {mode=$4} END {print mode}' "$OUT/tests.txt")"
if [ -n "$module" ]; then
	modules="${TEST_MODULES:-$LCX/../../sysroot/share/libc++/v1}"
	if [ ! -r "$modules/std.cppm" ] ||
		{ [ "$module" = "std.compat" ] && [ ! -r "$modules/std.compat.cppm" ]; }; then
		echo "build-libcxx-test: missing module source under $modules; set TEST_MODULES to the installed libc++ modules" >&2
		exit 1
	fi
	modules="$(cd "$modules" && pwd)"
	module_path_flag="-ffile-prefix-map=$modules=libcxx/modules"
	"$CXX" -fexperimental-library "$source_path_flag" "$module_path_flag" -std=c++23 -O1 -Wno-reserved-module-identifier \
		-c "$modules/std.cppm" -fmodule-output="$OBJ/std.pcm" -o "$OBJ/std.o"
	if [ "$module" = "std.compat" ]; then
		"$CXX" -fexperimental-library "$source_path_flag" "$module_path_flag" -std=c++23 -O1 -Wno-reserved-module-identifier \
			-c "$modules/std.compat.cppm" "-fmodule-file=std=$OBJ/std.pcm" -fmodule-output="$OBJ/std.compat.pcm" -o "$OBJ/std.compat.o"
	fi
fi

export CXX OBJ OUT LCX HERE source_path_flag module_path_flag
one() {
	IFS=$'\t' read -r name id threads module flags <<< "$1"
	local o="$OBJ/$id.o" module_flags=()
	if [ "$module" != "none" ]; then
		module_flags+=("$module_path_flag" "-fmodule-file=std=$OBJ/std.pcm")
	fi
	if [ "$module" = "std.compat" ]; then
		module_flags+=("-fmodule-file=std.compat=$OBJ/std.compat.pcm")
	fi
	local fixture=()
	case "${name#std/input.output/iostream.format/print.fun/}" in
		print.file|println.file|vprint_nonunicode.file|vprint_unicode.file)
			fixture=(-iquote "$HERE/print-fixture" "-ffile-prefix-map=$HERE/print-fixture=nonos/test/print-fixture") ;;
	esac
	# shellcheck disable=SC2086
	if ! "$CXX" -fexperimental-library "$source_path_flag" -std=c++23 -O1 -w -I"$LCX/test/support" -D__assert_fail=t_assert_fail "${fixture[@]}" "${module_flags[@]}" $flags \
		-c "$LCX/test/$name.pass.cpp" -o "$o.tmp" 2> "$o.err"; then
		echo "$name build-failed" >> "$OUT/build-failures.txt"
		rm -f "$o.tmp"
		return 0
	fi
	local preparation=0
	bash "$HERE/prepare-case-object.sh" "$id" "$o" 2>> "$o.err" || preparation=$?
	if [ "$preparation" -ne 0 ]; then
		printf '%s build-failed\n' "$name" >> "$OUT/build-failures.txt"
		cat "$o.err" >&2
		rm -f "$o.tmp" "$o"
		if [ "$preparation" -eq 2 ]; then return 2; fi
		return 0
	fi
	rm -f "$o.tmp" "$o.err"
	printf '%s\t%s\t%s\n' "$name" "$id" "$threads" > "$o.line"
}
export -f one
tr '\n' '\0' < "$OUT/tests.txt" | xargs -0 -n 1 -P "${JOBS:-4}" bash -c 'if [ "$#" -ne 0 ]; then one "$1"; fi' _
LC_ALL=C sort -o "$OUT/build-failures.txt" "$OUT/build-failures.txt"
bash "$HERE/link-inputs.sh" "$OBJ" "$OUT/built.txt"

{
	echo '/* generated by build-libcxx-test.sh */'
	while IFS=$'\t' read -r name id threads; do echo "T_ENTRY($id)"; done < "$OUT/built.txt"
	echo 'const struct { const char *name; int (*fn)(int, char **); int flags; } t_table[] = {'
	while IFS=$'\t' read -r name id threads; do echo "	{ \"$name\", $id, $threads },"; done < "$OUT/built.txt"
	echo '	{ 0, 0, 0 } };'
	echo 'const char *t_skips[][2] = {'
	while IFS=$'\t' read -r name why; do
		printf '\t{ "%s", "%s" },\n' "$name" "$(printf '%s' "$why" | sed 's/[\\"]/\\&/g')"
	done < "$OUT/skips.txt"
	while read -r name _; do echo "	{ \"$name\", \"does not build\" },"; done < "$OUT/build-failures.txt"
	echo '	{ 0, 0 } };'
	echo 'const char *t_known[][2] = { { 0, 0 } };'
} > "$OBJ/table.c"
RUNNER_DEFS=(-DAT_FILE='"/tmp/libcxx-test.at"' -DDONE_FILE='"/tmp/libcxx-test.done"'
	-DRUNNER_ROOT_WORKSPACE='"/tmp/libcxx-test.XXXXXX"')
"$CC" -O1 -w -include "$HERE/initializers.h" -c "$OBJ/table.c" -o "$OBJ/table.o"
"$CC" -O1 -w "${RUNNER_DEFS[@]}" -D_GNU_SOURCE -c "$ROOT/userland/nonos_musl/test/runner.c" -o "$OBJ/runner.o"
"$CC" -O1 -w -c "$HERE/assert_glue.c" -o "$OBJ/assert_glue.o"
"$CXX" -fexperimental-library -o "$OBJ/libcxx-test" @"$OBJ/link.rsp" "$OBJ/table.o" "$OBJ/runner.o" "$OBJ/assert_glue.o" -lpthread
# Native or not built: the Linux baseline is a program of the build machine.
case "$CXX" in */nonos-c++) bash "$ROOT/tools/nonos-native-check" program "${3:-x86_64}" "$OBJ/libcxx-test" "$(dirname "$CXX")" ;; esac
mv "$OBJ/libcxx-test" "$OUT/libcxx-test"
echo "libcxx-test: $(wc -l < "$OUT/built.txt") tests linked, $(wc -l < "$OUT/skips.txt") left out," \
	"$(wc -l < "$OUT/build-failures.txt") failed to build"
