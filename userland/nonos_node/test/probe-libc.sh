#!/usr/bin/env bash
# Build the probe C library: the musl release userland/nonos_musl pins, with
# the NONOS call seam (every call the library makes goes to __nonos_syscall)
# over probe_sys.c, which answers each call as the NONOS C library answers
# its number and sends the ones it does work for to this Linux host.
#   probe-libc.sh NONOS_MUSL_OUT PROBE_OUT
# NONOS_MUSL_OUT is what userland/nonos_musl/build.sh made for x86_64: its
# tarball is the pinned release and its src/src/nonos the C library whose
# cases are read. Output: PROBE_OUT/sysroot and PROBE_OUT/probe-cc, which
# compiles and links a static program for this host against it. A program
# built this way and run here shows which calls it makes that NONOS does not
# answer, without a booted NONOS. PROBE_ASSUME names calls (SYS_eventfd2 ...)
# to forward although the C library has no case for them: what a program
# would do on a C library that answered them.
set -euo pipefail
MUSL="$(cd "$1" && pwd)"
mkdir -p "$2"
OUT="$(cd "$2" && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
PORT="$HERE/../../nonos_musl"
[ "$(uname -m)" = x86_64 ] || { echo "probe-libc: the probe runs on an x86_64 Linux host" >&2; exit 2; }
VER="$(sed -n 's/^VER=//p' "$PORT/build.sh")"
SHA="$(sed -n 's/^SHA=//p' "$PORT/build.sh")"
echo "$SHA  $MUSL/musl-$VER.tar.gz" | sha256sum -c --quiet -

SRC="$OUT/src"
rm -rf "$SRC" "$OUT/sysroot"
mkdir -p "$SRC"
tar -xzf "$MUSL/musl-$VER.tar.gz" -C "$SRC" --strip-components=1
# The seam, as the NONOS library has it: the inline calls and the
# cancellation point. vfork goes, so vfork() is the fork the cases refuse.
# Thread start, thread exit and the thread pointer stay the traps of musl:
# NONOS makes those from its own calls, not from numbered ones.
cp "$PORT/overlay/arch/x86_64/syscall_arch.h" "$SRC/arch/x86_64/syscall_arch.h"
cp "$PORT/overlay/src/thread/x86_64/syscall_cp.s" "$SRC/src/thread/x86_64/syscall_cp.s"
rm "$SRC/src/process/x86_64/vfork.s"
patch -d "$SRC" -p1 -f -F 0 < "$PORT/strptime.patch" >/dev/null

# probe_cases.h: a call with any working case is forwarded; otherwise its
# fixed answer, a refusal as a negative errno.
mkdir -p "$SRC/src/nonos"
{
	awk -f "$HERE/probe-cases.awk" "$MUSL"/src/src/nonos/*.c
	for call in ${PROBE_ASSUME:-}; do echo "$call forward"; done
} | sort -u > "$OUT/cases.txt"
{
	echo 'static const long forwarded[] = {'
	awk '$2 == "forward" {printf "#ifdef %s\n\t%s,\n#endif\n", $1, $1}' "$OUT/cases.txt"
	echo '};'
	echo 'static const struct { long nr, answer; } fixed[] = {'
	awk 'NR == FNR {if ($2 == "forward") fw[$1] = 1; next}
		$2 != "forward" && !fw[$1] {
			v = $2; if (sub(/^=/, "", v) == 0) v = "-" v
			printf "#ifdef %s\n\t{ %s, %s },\n#endif\n", $1, $1, v
		}' "$OUT/cases.txt" "$OUT/cases.txt"
	echo '};'
} > "$SRC/src/nonos/probe_cases.h"
cp "$HERE/probe_sys.c" "$HERE/probe_rules.h" "$SRC/src/nonos/"

( cd "$SRC" && CC=clang AR=llvm-ar RANLIB=llvm-ranlib CFLAGS="-O2 -fPIC" LDFLAGS="-fuse-ld=lld" \
	./configure --prefix="$OUT/sysroot" --disable-shared --enable-static > "$OUT/configure.log" 2>&1 ) ||
	{ tail -n 30 "$OUT/configure.log" >&2; exit 1; }
nice -n 10 make -C "$SRC" -j"${JOBS:-2}" lib/libc.a lib/crt1.o lib/crti.o lib/crtn.o > "$OUT/make.log" 2>&1 ||
	{ tail -40 "$OUT/make.log" >&2; exit 1; }
make -C "$SRC" install-headers install-libs > "$OUT/install.log" 2>&1 || { tail -20 "$OUT/install.log" >&2; exit 1; }

cat > "$OUT/probe-cc" <<DRIVER
#!$(command -v bash)
# Compile and link a C program for this host against the probe C library.
set -euo pipefail
S="$OUT/sysroot"
common=(--sysroot="\$S" -nostdinc -isystem "\$S/include" -isystem "\$(clang -print-resource-dir)/include")
for a in "\$@"; do case "\$a" in -c|-S|-E) exec clang "\${common[@]}" "\$@" ;; esac; done
exec clang "\${common[@]}" -nostdlib -static -fuse-ld=lld "\$S/lib/crt1.o" "\$S/lib/crti.o" "\$@" \\
	"\$S/lib/libc.a" "\$(clang -print-libgcc-file-name)" "\$S/lib/crtn.o"
DRIVER
chmod +x "$OUT/probe-cc"
echo "probe-libc: $OUT/sysroot, $(grep -c forward "$OUT/cases.txt") calls forwarded${PROBE_ASSUME:+, assumed: $PROBE_ASSUME}"
