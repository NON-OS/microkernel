#!/usr/bin/env bash
# Perl for NONOS, checked on the build machine:
#   userland/nonos_perl/test/run.sh [nonos_perl-out [arch]]
# arch is x86_64 (the default, target/nonos_perl) or aarch64
# (target/nonos_perl-aarch64); build.sh made the directory.
# For either machine: config.sh of the build is the one nonos-config.sh
# writes (no dynamic loading, the extensions of ext.list), perl and
# miniperl are static PIEs with relative relocations alone and every trap
# in the C library (tools/nonos-native-check), neither names dlopen or
# dlsym, every path of the architecture library ends in the archname of
# that machine, and trap.c, which traps by itself, is refused as an object
# and as a program.
# On x86_64 the perl of host.sh (NONOS_PERL_HOST, default
# target/nonos_perl-host), the same release over the stock musl, runs the
# files of t/ named in records/ plain and under the call probe (host.sh).
# The results are kept in OUT/test. The probe predicts a booted run and is
# no evidence of one; nothing here runs a NONOS program (README.md).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_perl test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_perl$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
CHECK="$ROOT/tools/nonos-native-check"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_perl test: $*" >&2; exit 1; }
KEPT="$OUT/test"
rm -rf "$KEPT"
mkdir -p "$KEPT"

# The configuration the build was made from.
HOST="${NONOS_PERL_HOST:-$ROOT/target/nonos_perl-host}/build"
bash "$HERE/../nonos-config.sh" "$HOST" "$MUSL" "$ARCH" | cmp -s - "$OUT/build/config.sh" ||
	fail "$OUT/build/config.sh is not the one nonos-config.sh writes"
want="$(grep -v '^#' "$HERE/../ext.list" | paste -sd' ')"
grep -qx "static_ext=' $want'" "$OUT/build/config.sh" || fail "the static extensions are not those of ext.list"
grep -qx "usedl='undef'" "$OUT/build/config.sh" || fail "perl is built with dynamic loading"
# Every path of the architecture library ends in the archname of ARCH.
grep -qx "archname='$ARCH-linux'" "$OUT/build/config.sh" || fail "archname is not $ARCH-linux"
for k in archlib archlibexp installarchlib sitearch sitearchexp installsitearch; do
	grep -qx "$k='.*/$ARCH-linux'" "$OUT/build/config.sh" || fail "$k does not end in $ARCH-linux"
done

# The NONOS programs, as the loader takes them.
for p in perl miniperl; do
	bash "$CHECK" program "$ARCH" "$OUT/$p" "$MUSL" > "$KEPT/$p.native" || fail "$p is refused"
	llvm-nm "$OUT/$p" > "$KEPT/$p.nm"
	if grep -qw 'dlopen\|dlsym' "$KEPT/$p.nm"; then fail "$p names the dynamic loader"; fi
done
traps="$(sed -n 's/.*, \([0-9]*\) functions trap,.*/\1/p' "$KEPT/perl.native")"
# A program that traps by itself is refused, object and program.
"$MUSL/nonos-cc" -c -O2 -o "$WORK/trap.o" "$HERE/trap.c"
if bash "$CHECK" objects "$ARCH" "$WORK/trap.o" 2> "$WORK/trap.log"; then fail "the object of trap.c was kept"; fi
grep -q "traps into the kernel itself in: main" "$WORK/trap.log" || fail "trap.o refused for another reason"
"$MUSL/nonos-cc" -o "$WORK/trap" "$WORK/trap.o"
if bash "$CHECK" program "$ARCH" "$WORK/trap" "$MUSL" > "$WORK/trap.log" 2>&1; then fail "trap.c was kept as a program"; fi
grep -q "traps into the kernel itself, outside .* in: main" "$WORK/trap.log" || fail "the trap program refused for another reason"
nonos="NONOS perl and miniperl static PIEs, $traps functions of perl trap, all in the C library; trap.c refused"

if [ "$ARCH" != x86_64 ]; then
	echo "nonos_perl test $ARCH: host and probe not run: nothing here runs an $ARCH program; $nonos"
	exit 0
fi
bash "$HERE/host.sh" "$HOST" "$WORK" "$KEPT"
echo "nonos_perl test x86_64: $(cat "$KEPT/summary"); $nonos"
