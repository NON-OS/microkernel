#!/usr/bin/env bash
# Which Linux calls the NONOS ruby asks the NONOS C library for, checked on
# this x86_64 Linux host:
#   probe.sh NONOS_RUBY_OUT WORK PROGRAM [arguments]
# PROGRAM is ruby or miniruby. Its link line, as nonos-ruby-cc recorded it
# (OUT/build/PROGRAM.link), is linked again over the probe C library: the
# pinned musl with the same seam the NONOS C library has (every call of the
# library goes to __nonos_syscall, overlay/arch/x86_64/syscall_arch.h and
# overlay/src/thread/x86_64/syscall_cp.s) and probe_shim.c behind it, which
# forwards to this host only the calls the NONOS C library has a case for.
# So the objects that run are the ones the NONOS program is made of. The
# program runs with the arguments; its output is printed, its stderr goes to
# WORK/stderr, the calls with no case to WORK/unanswered and the ones refused
# as the NONOS C library refuses them to WORK/refused, each by name
# (probe_names.sh). The linked program stays as WORK/PROGRAM-probe.
set -euo pipefail
OUT="$(cd "$1" && pwd)" WORK="$(cd "$2" && pwd)" PROG="$3"
shift 3
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
NMUSL="$ROOT/userland/nonos_musl"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl}"
TRIPLE=x86_64-unknown-linux-musl
P="$OUT/probe"

# The probe C library, built once for what it is made from. The tarball is
# the one the NONOS C library was built from, held to the same pinned sha256.
SEAM=("$NMUSL/overlay/arch/x86_64/syscall_arch.h" "$NMUSL/overlay/src/thread/x86_64/syscall_cp.s")
cases() { grep -ho 'case SYS_[a-z0-9_]*' "$NMUSL"/overlay/src/nonos/*.c | sed 's/case //' | sort -u; }
KEY="$( { cat "$HERE"/probe_shim.c "$HERE"/probe_*.h "${SEAM[@]}" "$NMUSL/strptime.patch"; sed -n '/^VER=/p; /^SHA=/p' "$NMUSL/build.sh"; cases; } | sha256sum)"
if [ "$(cat "$P/.built" 2>/dev/null)" != "$KEY" ]; then
	VER="$(sed -n 's/^VER=//p' "$NMUSL/build.sh")"
	SHA="$(sed -n 's/^SHA=//p' "$NMUSL/build.sh")"
	TARBALL="${MUSL_TARBALL:-$MUSL/musl-$VER.tar.gz}"
	echo "$SHA  $TARBALL" | sha256sum -c --quiet -
	rm -rf "$P"
	mkdir -p "$P/src"
	tar -xzf "$TARBALL" -C "$P/src" --strip-components=1
	# vfork.s traps by itself; without it vfork is fork, which the shim refuses.
	rm "$P/src/src/process/x86_64/vfork.s"
	cp "${SEAM[0]}" "$P/src/arch/x86_64/syscall_arch.h"
	cp "${SEAM[1]}" "$P/src/src/thread/x86_64/syscall_cp.s"
	patch -d "$P/src" -p1 -f -F 0 < "$NMUSL/strptime.patch" >/dev/null
	mkdir -p "$P/src/src/nonos"
	{
		printf 'static const long answered[] = {\n'
		cases | while read -r s; do printf '#ifdef %s\n\t%s,\n#endif\n' "$s" "$s"; done
		printf '};\n'
	} > "$P/src/src/nonos/answered.h"
	cp "$HERE/probe_shim.c" "$P/src/src/nonos/sys.c"
	cp "$HERE"/probe_*.h "$P/src/src/nonos/"
	( cd "$P/src" && CC="${MUSL_CC:-clang}" AR=llvm-ar RANLIB=llvm-ranlib CFLAGS="--target=$TRIPLE -fPIC -O2" \
		LDFLAGS="-fuse-ld=lld" ./configure --target="$TRIPLE" --disable-shared --enable-static > "$P/configure.log" 2>&1 ) ||
		{ tail -n 30 "$P/configure.log" >&2; exit 1; }
	make -C "$P/src" -j"${JOBS:-2}" > "$P/make.log" 2>&1 || { tail -n 30 "$P/make.log" >&2; exit 1; }
	echo "$KEY" > "$P/.built"
fi

# The recorded link line, without its -o, over the probe C library.
[ -f "$OUT/build/$PROG.link" ] || { echo "probe: no $OUT/build/$PROG.link: run build.sh" >&2; exit 1; }
args=()
skip=0
while IFS= read -r a; do
	if [ $skip = 1 ]; then skip=0; continue; fi
	if [ "$a" = -o ]; then skip=1; continue; fi
	args+=("$a")
done < "$OUT/build/$PROG.link"
rt="$(clang --target=$TRIPLE -print-libgcc-file-name 2>/dev/null || true)"
[ -f "$rt" ] || rt=""
L="$P/src/lib"
( cd "$OUT/build" && clang --target=$TRIPLE -nostdlib -static -fuse-ld=lld -Wno-unused-command-line-argument -L"$L" \
	"$L/crt1.o" "$L/crti.o" "${args[@]}" "$L/libc.a" ${rt:+"$rt"} "$L/crtn.o" -o "$WORK/$PROG-probe" )

# Bounded: a program left without an answer may wait for ever, and the call
# it was refused is named in the log before it does.
status=0
: > "$WORK/probe.log"
NONOS_PROBE_LOG="$WORK/probe.log" timeout "${PROBE_LIMIT:-300}" "$WORK/$PROG-probe" "$@" 2> "$WORK/stderr" || status=$?
bash "$HERE/probe_names.sh" "$WORK/probe.log" unanswered > "$WORK/unanswered"
bash "$HERE/probe_names.sh" "$WORK/probe.log" refused > "$WORK/refused"
exit $status
