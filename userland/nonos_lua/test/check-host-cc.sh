#!/usr/bin/env bash
# Hold the host-cc of host-musl.sh to the musl it belongs to:
#   userland/nonos_lua/test/check-host-cc.sh MUSL-DIR
# MUSL-DIR is the OUT of host-musl.sh, built there when it is not yet. A
# program that calls frexpl, ldexpl, scalbn and errno links with -lm while
# LIBRARY_PATH names a directory of decoy libraries, as the search path of a
# compiler names the libm of glibc. It must link from the sysroot alone (the
# lld trace lists no other input), run and give the answers of musl, be
# static with no interpreter, and fail on a library missing from the
# sysroot and on -l passed to the linker. The same checks run against the
# host-cc as it was before (planted), which must fail them.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
HCC="$(bash "$HERE/host-musl.sh" "${1:?name the host-musl.sh output directory}")"
S="$(dirname "$HCC")/sysroot"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/decoy" "$work/obj"

cat > "$work/decoy.c" <<'C'
long double frexpl(long double x, int *e) { (void)x; *e = 99; return 0; }
int deflate(void) { return 1; }
C
clang -c "$work/decoy.c" -o "$work/decoy/decoy.o"
llvm-ar rc "$work/decoy/libm.a" "$work/decoy/decoy.o"
llvm-ar rc "$work/decoy/libz.a" "$work/decoy/decoy.o"
cat > "$work/obj/p.c" <<'C'
#include <errno.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
int main(void)
{
	int e;
	long double m = frexpl(48.0L, &e);
	errno = 0;
	strtol("99999999999999999999", 0, 10);
	printf("%d %.3Lf %.1Lf %.1f %d\n", e, m, ldexpl(3.0L, 4), scalbn(1.5, 3), errno == ERANGE);
	return 0;
}
C

check() { # CC: 0 when every check holds, else the count that failed
	local cc="$1" bad=0 p="$work/obj/p"
	rm -f "$p" "$p.o" "$work/trace"
	"$cc" -O1 -fno-builtin -c "$work/obj/p.c" -o "$p.o"
	if ! LIBRARY_PATH="$work/decoy" "$cc" -o "$p" "$p.o" -lm \
		-Wl,--trace > "$work/trace" 2> "$work/link.err"; then
		echo "  -lm: the link failed: $(grep -m1 -o 'undefined symbol: .*' "$work/link.err" || head -1 "$work/link.err")"
		return 1
	fi
	if grep -v -e "^$S/" -e "^$work/obj/" "$work/trace" | grep -q .; then
		echo "  -lm: linked from outside the sysroot: $(grep -v -e "^$S/" -e "^$work/obj/" "$work/trace" | head -1)"
		bad=$((bad + 1))
	fi
	grep -q "^$S/lib/libc.a(frexpl" "$work/trace" ||
		{ echo "  -lm: frexpl did not come from the sysroot"; bad=$((bad + 1)); }
	[ "$("$p")" = "6 0.750 48.0 12.0 1" ] || { echo "  run: $("$p")"; bad=$((bad + 1)); }
	! readelf -lW "$p" | grep -q INTERP || { echo "  readelf: an interpreter is named"; bad=$((bad + 1)); }
	! readelf -dW "$p" | grep -q NEEDED || { echo "  readelf: a shared library is needed"; bad=$((bad + 1)); }
	if LIBRARY_PATH="$work/decoy" "$cc" -o "$p.z" "$p.o" -lz -lm > /dev/null 2>&1; then
		echo "  -lz: linked although the sysroot holds no libz.a"; bad=$((bad + 1))
	fi
	if LIBRARY_PATH="$work/decoy" "$cc" -o "$p.w" "$p.o" -Wl,-lm > /dev/null 2>&1; then
		echo "  -Wl,-lm: passed past host-cc to the linker"; bad=$((bad + 1))
	fi
	return $((bad != 0))
}

echo "== host-cc of host-musl.sh: every check holds"
check "$HCC" || { echo "host-cc: FAIL"; exit 1; }
# The host-cc host-musl.sh wrote before: no -L, every -l left to the linker.
cat > "$work/planted" <<EOF
#!$(command -v bash)
set -euo pipefail
S="$S"
common=(-nostdinc -isystem "\$S/include" -isystem "\$(clang -print-resource-dir)/include")
for a in "\$@"; do case "\$a" in -c) exec clang "\${common[@]}" "\$@" ;; esac; done
exec clang "\${common[@]}" -nostdlib -static -fuse-ld=lld "\$S/lib/crt1.o" "\$S/lib/crti.o" "\$@" "\$S/lib/libc.a" "\$S/lib/crtn.o"
EOF
chmod +x "$work/planted"
echo "== the host-cc before the fix (planted): the checks fail"
if check "$work/planted"; then
	echo "NOT CAUGHT planted: the old host-cc passes"; exit 1
fi
echo "CAUGHT planted"
echo "host-cc: links only the musl of $S"
