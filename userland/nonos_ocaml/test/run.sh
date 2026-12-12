#!/usr/bin/env bash
# OCaml for NONOS, checked on the build machine:
#   userland/nonos_ocaml/test/run.sh [nonos_ocaml-out [arch]]
# arch is x86_64 (the default, target/nonos_ocaml) or aarch64
# (target/nonos_ocaml-aarch64); build.sh and suite/build.sh made the
# directory. For either machine: the cross compiler targets that machine
# through nonos-cc, with no shared library and the systhreads library;
# ocamlrun, hello and ocaml-test are static PIEs with relative relocations
# alone and every trap in the C library (tools/nonos-native-check), and
# name neither dlopen nor dlsym; and trap.c of userland/nonos_perl/test,
# which traps by itself, is refused as an object and as a program.
# On x86_64 the same objects are linked with the stock musl
# (userland/nonos_lua/test/host-musl.sh) and run here: hello by ocamlopt
# and by ocamlc -output-complete-exe (the bytecode interpreter of the
# build) print the line of hello.expected, and test/host.sh runs
# ocaml-test, plain and under the call probe. The results are kept in
# OUT/test. The probe predicts a booted run and is no evidence of one;
# nothing here runs a NONOS program.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" CAML=amd64 ;;
	aarch64) SUFFIX="-aarch64" CAML=arm64 ;;
	*) echo "nonos_ocaml test: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_ocaml$SUFFIX}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}" && pwd)"
CHECK="$ROOT/tools/nonos-native-check"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_ocaml test: $*" >&2; exit 1; }
KEPT="$OUT/test"
rm -rf "$KEPT"
mkdir -p "$KEPT"

# The configuration the cross compiler was made with.
X="$OUT/cross"
[ "$(cat "$X/.nonos-arch" 2>/dev/null)" = "$ARCH" ] || fail "$OUT is not a build for $ARCH"
OPT="$X/bin/ocamlopt.opt"
"$OPT" -config > "$KEPT/config"
want="architecture: $CAML
native_c_compiler: $MUSL/nonos-cc
supports_shared_libraries: false
systhread_supported: true
target: $ARCH-unknown-linux-musl"
got="$(grep -E '^(architecture|supports_shared_libraries|systhread_supported|target):' "$KEPT/config"
	sed -n 's/^\(native_c_compiler: [^ ]*\).*/\1/p' "$KEPT/config")"
[ "$(LC_ALL=C sort <<< "$got")" = "$want" ] || fail "the cross compiler is configured as: $(paste -sd';' <<< "$got")"

# The NONOS programs, as the loader takes them.
nonos=""
for p in ocamlrun hello test-suite/ocaml-test; do
	[ -f "$OUT/$p" ] || fail "no $OUT/$p: run build.sh and suite/build.sh first"
	n="$(basename "$p")"
	bash "$CHECK" program "$ARCH" "$OUT/$p" "$MUSL" > "$KEPT/$n.native" || fail "$n is refused"
	if llvm-nm "$OUT/$p" | grep -qw 'dlopen\|dlsym'; then fail "$n names the dynamic loader"; fi
	nonos="$nonos $n $(sed -n 's/.*, \([0-9]*\) functions trap,.*/\1/p' "$KEPT/$n.native"),"
done
# A program that traps by itself is refused, object and program.
TRAP="$ROOT/userland/nonos_perl/test/trap.c"
"$MUSL/nonos-cc" -c -O2 -o "$WORK/trap.o" "$TRAP"
if bash "$CHECK" objects "$ARCH" "$WORK/trap.o" 2> "$WORK/trap.log"; then fail "the object of trap.c was kept"; fi
grep -q "traps into the kernel itself in: main" "$WORK/trap.log" || fail "trap.o refused for another reason"
"$MUSL/nonos-cc" -o "$WORK/trap" "$WORK/trap.o"
if bash "$CHECK" program "$ARCH" "$WORK/trap" "$MUSL" > "$WORK/trap.log" 2>&1; then fail "trap.c was kept as a program"; fi
grep -q "traps into the kernel itself, outside .* in: main" "$WORK/trap.log" || fail "the trap program refused for another reason"
nonos="NONOS static PIEs, functions that trap, all in the C library:${nonos%,}; trap.c refused"

if [ "$ARCH" != x86_64 ]; then
	echo "nonos_ocaml test $ARCH: host and probe not run: nothing here runs an $ARCH program; $nonos"
	exit 0
fi
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "${NONOS_OCAML_HOST:-$ROOT/target/nonos_ocaml-host}/musl")"
cp "$HERE/../hello.ml" "$WORK/hello.ml"
"$OPT" -cc "$HCC" -o "$WORK/hello" "$WORK/hello.ml" > "$WORK/hello.log" 2>&1 || { cat "$WORK/hello.log" >&2; fail "hello did not link"; }
"$X/bin/ocamlc.opt" -cc "$HCC" -output-complete-exe -o "$WORK/hello.byte" "$WORK/hello.ml" > "$WORK/hello.log" 2>&1 ||
	{ cat "$WORK/hello.log" >&2; fail "hello.byte did not link"; }
for h in hello hello.byte; do
	"$WORK/$h" > "$KEPT/$h.out" || fail "$h ended with $?"
	diff -u "$HERE/hello.expected" "$KEPT/$h.out" || fail "$h printed another line"
done
bash "$HERE/host.sh" "$OUT" "$KEPT"
echo "nonos_ocaml test x86_64: hello and hello.byte on the stock musl print hello.expected; $(cat "$KEPT/summary"); $nonos"
