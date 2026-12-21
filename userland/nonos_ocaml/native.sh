#!/usr/bin/env bash
# The OCaml toolchain that runs on NONOS itself, from what build.sh made:
#   userland/nonos_ocaml/native.sh [nonos_ocaml-out [arch]]
# arch is x86_64 (the default, target/nonos_ocaml) or aarch64
# (target/nonos_ocaml-aarch64). ocamlrun is the NONOS program build.sh
# checked; ocamlc, the bytecode compiler, and ocaml, the toplevel, are
# bytecode linked by the cross ocamlc from the compiler libraries of the
# target, so they run under that ocamlrun and make bytecode for it. Neither
# starts another program for a bytecode build, so neither needs a C
# compiler or a linker on NONOS (native.md).
# Output, whole on its own, under OUT/toolchain:
#   bin/ocamlrun   the bytecode interpreter, stripped
#   bin/ocamlc     the bytecode compiler
#   bin/ocaml      the toplevel
#   lib/ocaml      the standard library as a bytecode build reads it
#   sizes.txt      the bytes of each, as native.md records them
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_ocaml native: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="$(cd "${1:-$ROOT/target/nonos_ocaml$SUFFIX}" && pwd)"
X="$OUT/cross" T="$OUT/toolchain"
[ "$(cat "$X/.nonos-arch" 2>/dev/null)" = "$ARCH" ] && [ -f "$OUT/ocamlrun" ] ||
	{ echo "nonos_ocaml native: $OUT is not a build.sh output for $ARCH" >&2; exit 1; }
L="$X/lib/ocaml" CL="$X/lib/ocaml/compiler-libs"
rm -rf "$T"
mkdir -p "$T/bin" "$T/lib/ocaml"

llvm-strip -o "$T/bin/ocamlrun" "$OUT/ocamlrun"
"$X/bin/ocamlc.opt" -o "$T/bin/ocamlc" -I +compiler-libs \
	ocamlcommon.cma ocamlbytecomp.cma "$CL/main.cmo"
"$X/bin/ocamlc.opt" -linkall -o "$T/bin/ocaml" -I +compiler-libs \
	ocamlcommon.cma ocamlbytecomp.cma ocamltoplevel.cma "$CL/topstart.cmo"
# The standard library alone: the interfaces and archive a bytecode build
# links, and the two files ocamlc reads to write a program. unix, str and
# threads are left out: each needs C stubs, which only a C link (-custom)
# can add, and NONOS has no shared object to load them from.
cp "$L"/*.cmi "$L/stdlib.cma" "$L/std_exit.cmo" "$L/runtime-launch-info" "$L/ld.conf" "$T/lib/ocaml/"

{
	for f in bin/ocamlrun bin/ocamlc bin/ocaml; do echo "$f $(stat -c %s "$T/$f")"; done
	echo "lib/ocaml $(du -sb "$T/lib/ocaml" | cut -f1)"
	echo "total $(du -sb "$T/bin" "$T/lib" | awk '{n += $1} END {print n}')"
} > "$T/sizes.txt"
echo "nonos_ocaml native: $T for $ARCH; $(tr '\n' ';' < "$T/sizes.txt")"
