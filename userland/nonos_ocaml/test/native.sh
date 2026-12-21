#!/usr/bin/env bash
# The OCaml toolchain of native.sh, checked on the build machine:
#   userland/nonos_ocaml/test/native.sh [nonos_ocaml-out]
# x86_64 alone, as it runs here. The NONOS ocamlrun is checked by
# test/run.sh; this runs the bytecode of OUT/toolchain under the same
# runtime objects linked with the stock musl (userland/nonos_lua/test/
# host-musl.sh), with the standard library of OUT/toolchain alone:
#   - bin/ocamlc compiles hello.ml, and the bytecode it makes prints
#     hello.expected (a second domain and an effect handler among it);
#   - bin/ocaml, the toplevel, reads definitions and prints their values;
#   - a program that names unix, which the toolchain leaves out, is refused.
# Nothing here runs a NONOS program.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_ocaml}" && pwd)"
T="$OUT/toolchain"
fail() { echo "nonos_ocaml native test: $*" >&2; exit 1; }
[ -f "$T/sizes.txt" ] || fail "no $T: run native.sh first"
[ "$(cat "$OUT/cross/.nonos-arch")" = x86_64 ] || fail "$OUT is not an x86_64 build: nothing here runs it"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
HCC="$(bash "$ROOT/userland/nonos_lua/test/host-musl.sh" "${NONOS_OCAML_HOST:-$ROOT/target/nonos_ocaml-host}/musl")"
"$HCC" -o "$WORK/ocamlrun" "$OUT/build/runtime/prims.o" "$OUT/cross/lib/ocaml/libcamlrun.a" -lm -lpthread
export OCAMLLIB="$T/lib/ocaml"
run="$WORK/ocamlrun"

cp "$HERE/../hello.ml" "$WORK/hello.ml"
(cd "$WORK" && "$run" "$T/bin/ocamlc" -o hello.byte hello.ml) || fail "ocamlc did not compile hello.ml"
"$run" "$WORK/hello.byte" > "$WORK/hello.out" || fail "hello.byte ended with $?"
diff -u "$HERE/hello.expected" "$WORK/hello.out" || fail "hello.byte printed another line"

printf '%s\n' 'let rec fib n = if n < 2 then n else fib (n - 1) + fib (n - 2);;' \
	'Printf.printf "fib %d\n" (fib 20);;' > "$WORK/top.ml"
"$run" "$T/bin/ocaml" -noinit -noprompt < "$WORK/top.ml" > "$WORK/top.out" 2>&1 || fail "the toplevel ended with $?"
printf '%s\n' 'OCaml version 5.5.2' 'Enter #help;; for help.' '' 'val fib : int -> int = <fun>' 'fib 6765' \
	'- : unit = ()' '' | diff -u - "$WORK/top.out" ||
	fail "the toplevel printed other lines"

printf 'let () = print_float (Unix.gettimeofday ())\n' > "$WORK/clock.ml"
if (cd "$WORK" && "$run" "$T/bin/ocamlc" -o clock.byte clock.ml) > "$WORK/clock.log" 2>&1; then
	fail "a program naming unix was compiled"
fi
grep -q "Unbound module Unix" "$WORK/clock.log" || { cat "$WORK/clock.log" >&2; fail "unix refused for another reason"; }
echo "nonos_ocaml native test: ocamlc compiles hello.ml and its bytecode prints hello.expected;" \
	"the toplevel answers; unix refused; $(tr '\n' ';' < "$T/sizes.txt")"
