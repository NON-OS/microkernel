#!/usr/bin/env bash
# PHP for NONOS, checked on the build machine:
#   userland/nonos_php/test/run.sh [nonos_php-out [arch]]
# arch is x86_64 (the default, target/nonos_php) or aarch64
# (target/nonos_php-aarch64); build.sh made the directory.
# For either machine: the build is for that machine, with exactly the
# extensions of configure.args, no dynamic loading, no PCRE JIT and no
# OPcache, and the answers of config.nonos in php_config.h (on x86_64, the
# php_config.h of the build machine but for those); php is a static
# PIE with relative relocations alone and every trap in the C library
# (tools/nonos-native-check) and names neither dlopen nor dlsym; and
# trap.c of userland/nonos_perl/test, which traps by itself, is refused as
# an object and as a program.
# On x86_64 the php of host.sh (NONOS_PHP_HOST, default
# target/nonos_php-host), the same release over the stock musl, runs
# exec, shell_exec, system, popen and proc_open under the call probe, each
# of which must fail, and php-test (suite/host.sh) under the probe, which
# must give the records of php-test.expected with no call left without a
# case and the refusals of refused.expected. The results are kept in
# OUT/test. The probe predicts a booted run and is no evidence of one;
# nothing here runs a NONOS program.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_php test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_php$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
CHECK="$ROOT/tools/nonos-native-check"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_php test: $*" >&2; exit 1; }
KEPT="$OUT/test"
rm -rf "$KEPT"
mkdir -p "$KEPT"

# The configuration the build was made with.
B="$OUT/build"
[ "$(cat "$B/.nonos-arch" 2>/dev/null)" = "$ARCH" ] || fail "$OUT is not a build for $ARCH"
want="$(sed -n 's/^--\(enable\|with\)-\([a-z]*\)$/\2/p' "$HERE/../configure.args" | grep -vx 'cli\|static' |
	cat - <(printf '%s\n' date hash json pcre random reflection spl standard) | LC_ALL=C sort | paste -sd' ')"
got="$(grep -o 'phpext_[a-z]*_ptr' "$B/main/internal_functions.c" | sed 's/phpext_\(.*\)_ptr/\1/' | LC_ALL=C sort -u | paste -sd' ')"
[ "$got" = "$want" ] || fail "the extensions are $got, not $want"
for undef in HAVE_LIBDL HAVE_PCRE_JIT_SUPPORT COOKIE_SEEKER_USES_OFF64_T WORDS_BIGENDIAN; do
	grep -qx "/\* #undef $undef \*/" "$B/main/php_config.h" || fail "$undef is defined in php_config.h"
done
[ ! -e "$B/modules/opcache.so" ] && ! grep -q 'opcache' "$B/main/internal_functions.c" || fail "OPcache is built"

# The NONOS program, as the loader takes it.
bash "$CHECK" program "$ARCH" "$OUT/php" "$MUSL" > "$KEPT/php.native" || fail "php is refused"
llvm-nm "$OUT/php" > "$KEPT/php.nm"
if grep -qw 'dlopen\|dlsym' "$KEPT/php.nm"; then fail "php names the dynamic loader"; fi
traps="$(sed -n 's/.*, \([0-9]*\) functions trap,.*/\1/p' "$KEPT/php.native")"
# A program that traps by itself is refused, object and program.
TRAP="$ROOT/userland/nonos_perl/test/trap.c"
"$MUSL/nonos-cc" -c -O2 -o "$WORK/trap.o" "$TRAP"
if bash "$CHECK" objects "$ARCH" "$WORK/trap.o" 2> "$WORK/trap.log"; then fail "the object of trap.c was kept"; fi
grep -q "traps into the kernel itself in: main" "$WORK/trap.log" || fail "trap.o refused for another reason"
"$MUSL/nonos-cc" -o "$WORK/trap" "$WORK/trap.o"
if bash "$CHECK" program "$ARCH" "$WORK/trap" "$MUSL" > "$WORK/trap.log" 2>&1; then fail "trap.c was kept as a program"; fi
grep -q "traps into the kernel itself, outside .* in: main" "$WORK/trap.log" || fail "the trap program refused for another reason"
nonos="NONOS php a static PIE, $traps functions trap, all in the C library; trap.c refused"

if [ "$ARCH" != x86_64 ]; then
	echo "nonos_php test $ARCH: host and probe not run: nothing here runs an $ARCH program; $nonos"
	exit 0
fi
HOST="${NONOS_PHP_HOST:-$ROOT/target/nonos_php-host}/build"
# configure of the cross build finds what that of the build machine finds,
# but for dynamic loading, which NONOS has not, and the CPU builtins of the
# compiler, clang for NONOS and that of the stock musl on the build machine.
defs() { grep -E '^#define|^/\* #undef' "$1" | grep -vE ' (HAVE_LIBDL|PHP_HAVE_BUILTIN_CPU_INIT|PHP_HAVE_BUILTIN_CPU_SUPPORTS)( |$)'; }
diff <(defs "$HOST/main/php_config.h") <(defs "$B/main/php_config.h") > "$KEPT/config.diff" ||
	fail "php_config.h is not that of the build machine: $(head -n 6 "$KEPT/config.diff" | paste -sd' ')"
bash "$HERE/host.sh" "$HOST" "$WORK" "$KEPT"
echo "nonos_php test x86_64: $(cat "$KEPT/summary"); $nonos"
