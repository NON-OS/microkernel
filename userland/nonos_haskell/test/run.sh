#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# GHC for NONOS, checked on the build machine:
#   bash userland/nonos_haskell/test/run.sh [nonos_haskell-out]
# OUT (default target/nonos_haskell) is the x86_64 build of build.sh, with
# suite/build.sh run in it. hello, hello-threaded and haskell-test are
# static PIEs with relative relocations alone and every trap in the NONOS
# C library (tools/nonos-native-check), and name neither dlopen nor dlsym.
# hello.hs is then compiled again by the cross compiler and linked with the
# stock musl (host-cc.sh), plain and threaded, and run here: both print
# hello.expected. The plain one is linked once more with -V0, no tick, so
# that the runtime starts no thread (the call probe refuses the clone of a
# pthread of the stock musl, which the NONOS C library never makes), and
# run under the probe of userland/nonos_lua/test/probe.sh, held to the
# calls the NONOS C library has a case for: it must print hello.expected,
# leave no call without a case and meet no refusal. Last,
# suite/host.sh gives the records of haskell-test.expected. The probe
# predicts a booted run and is no evidence of one; nothing here runs a
# NONOS program. Results are kept in OUT/test.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_haskell}" && pwd)"
MUSL="$(cd "${NONOS_MUSL:-$ROOT/target/nonos_musl}" && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "nonos_haskell test: $*" >&2; exit 1; }
KEPT="$OUT/test"
rm -rf "$KEPT"
mkdir -p "$KEPT"
for p in hello hello-threaded test-suite/haskell-test; do
	[ -f "$OUT/$p" ] || fail "no $OUT/$p: run build.sh and suite/build.sh first"
	n="$(basename "$p")"
	bash "$ROOT/tools/nonos-native-check" program x86_64 "$OUT/$p" "$MUSL" > "$KEPT/$n.native" || fail "$n is refused"
	if llvm-nm "$OUT/$p" | grep -qw 'dlopen\|dlsym'; then fail "$n names the dynamic loader"; fi
done
HCC="$(bash "$HERE/host-cc.sh" "$WORK")"
cp "$HERE/../hello.hs" "$WORK/hello.hs"
for way in plain threaded; do
	flags=(-fPIC -O -optl-Wl,--gc-sections -pgmc "$HCC" -pgml "$HCC")
	[ "$way" = plain ] || flags+=(-threaded)
	(cd "$WORK" && rm -f hello.o hello.hi && "$OUT/ghc" "${flags[@]}" -o "hello-$way" hello.hs) \
		> "$KEPT/hello-$way.log" 2>&1 || { cat "$KEPT/hello-$way.log" >&2; fail "hello ($way) did not link"; }
	"$WORK/hello-$way" > "$KEPT/hello-$way" || fail "hello ($way) ended with $?"
	diff -u "$HERE/../hello.expected" "$KEPT/hello-$way" || fail "hello ($way) is not hello.expected"
done
(cd "$WORK" && rm -f hello.o hello.hi && "$OUT/ghc" -fPIC -O -optl-Wl,--gc-sections -pgmc "$HCC" \
	-pgml "$HCC" -with-rtsopts=-V0 -o hello-tickless hello.hs) > "$KEPT/hello-tickless.log" 2>&1 || fail "hello (tickless) did not link"
mkdir "$WORK/probe"
bash "$ROOT/userland/nonos_lua/test/probe.sh" "$WORK/probe" "$WORK/hello-tickless" \
	> "$KEPT/hello-probed" 2> "$KEPT/hello-probed.err" || fail "hello under the probe ended with $?"
diff -u "$HERE/../hello.expected" "$KEPT/hello-probed" || fail "hello under the probe is not hello.expected"
[ ! -s "$WORK/probe/unanswered" ] || fail "calls the NONOS C library does not answer: $(paste -sd';' "$WORK/probe/unanswered")"
[ ! -s "$WORK/probe/refused" ] || fail "refused under the probe: $(paste -sd';' "$WORK/probe/refused")"
bash "$HERE/../suite/host.sh" "$OUT" > "$KEPT/haskell-test" 2> "$KEPT/haskell-test.err" ||
	{ tail -n 5 "$KEPT/haskell-test.err" >&2; fail "haskell-test did not end"; }
diff -u "$HERE/haskell-test.expected" "$KEPT/haskell-test" > "$KEPT/haskell-test.diff" ||
	fail "haskell-test is not haskell-test.expected: $KEPT/haskell-test.diff"
echo "nonos_haskell test: hello, hello-threaded and haskell-test native; hello on the stock musl, plain and" \
	"threaded, and under the probe with no call refused; haskell-test:" \
	"$(tail -n 1 "$KEPT/haskell-test")"
