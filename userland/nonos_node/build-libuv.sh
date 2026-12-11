#!/usr/bin/env bash
# Build libuv for NONOS: deps/uv of the pinned Node.js release
# (tools/nonos_node) as a static library on the NONOS C library, compiled by
# nonos-cc (userland/nonos_musl). libuv is C, so no C++ runtime is linked.
#   userland/nonos_node/build-libuv.sh [out-dir [arch]]
# arch is x86_64 (the default, out-dir target/nonos_node) or aarch64
# (target/nonos_node-aarch64). The C library for the same machine comes
# first: NONOS_MUSL (default target/nonos_musl, or target/nonos_musl-aarch64).
# Output: OUT/libuv.a, OUT/include, OUT/backend (epoll or poll) and
# OUT/cflags, the flags a program using this libuv is compiled with. UV_CC
# names another compiler driver than nonos-cc: test/run.sh builds the same
# sources with the probe C library that way.
#
# The event loop: where the C library answers epoll_create1 and eventfd2 (its
# sources say so), libuv is built as for Linux, linux.c, whose loop waits in
# epoll and is woken through an eventfd. A C library without them gets libuv
# built as for a POSIX system with no event queue of its own, whose loop
# waits in poll(2): the platform files libuv builds for Cygwin, and its
# conditionals for such a system (__GNU__ in place of __linux__, in the
# library and in every program that includes uv.h). UV_BACKEND=epoll or
# poll overrides the choice.
#
# libuv traps nowhere by itself: its raw calls are syscall(2) of the C
# library, which goes to __nonos_syscall (README.md lists them). check-traps.sh
# reads every object for a trap (syscall on x86_64, svc on aarch64) and one
# that holds any stops the build.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
ARCH="${2:-x86_64}"
case "$ARCH" in
	x86_64) SUFFIX="" ;;
	aarch64) SUFFIX="-aarch64" ;;
	*) echo "nonos_node: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
OUT="${1:-$ROOT/target/nonos_node$SUFFIX}"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl$SUFFIX}"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
for f in "$MUSL/sysroot/lib/libc.a" "$MUSL/nonos-cc" "$MUSL/src/src/nonos/sys.c"; do
	[ -e "$f" ] || { echo "nonos_node: $f missing: build userland/nonos_musl first" >&2; exit 1; }
done
grep -q -- "--target=$ARCH-" "$MUSL/nonos-cc" || { echo "nonos_node: $MUSL is not built for $ARCH" >&2; exit 1; }

SRC="$(cd "$ROOT/tools" && python3 -m nonos_node node "$ROOT/target/node-src" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}" --part deps/uv)"
UV="$SRC/deps/uv"

cases="$(cat "$MUSL"/src/src/nonos/*.c)"
if grep -q 'case SYS_epoll_create1' <<< "$cases" && grep -q 'case SYS_eventfd2' <<< "$cases"; then
	BACKEND=epoll
else
	BACKEND=poll
fi
BACKEND="${UV_BACKEND:-$BACKEND}"
COMMON="fs-poll idna inet random strscpy strtok thread-common threadpool timer uv-common
	uv-data-getter-setters version unix/async unix/core unix/dl unix/fs unix/getaddrinfo
	unix/getnameinfo unix/loop unix/loop-watcher unix/pipe unix/poll unix/process
	unix/random-devurandom unix/signal unix/stream unix/tcp unix/thread unix/tty unix/udp
	unix/procfs-exepath"
USE="-I$OUT/include -D_LARGEFILE_SOURCE -D_FILE_OFFSET_BITS=64"
case "$BACKEND" in
	epoll)
		# include/ here holds the one header of the Linux kernel udp.c reads.
		PLATFORM="unix/linux unix/proctitle unix/random-getrandom unix/random-sysctl-linux"
		USE="$USE -D_POSIX_C_SOURCE=200112" KERNEL="-isystem $HERE/include" ;;
	poll)
		PLATFORM="unix/posix-poll unix/cygwin unix/bsd-ifaddrs unix/no-fsevents unix/no-proctitle
			unix/posix-hrtime unix/sysinfo-loadavg unix/sysinfo-memory"
		USE="$USE -U__linux__ -D__GNU__" KERNEL="" ;;
	*) echo "nonos_node: UV_BACKEND is epoll or poll" >&2; exit 2 ;;
esac

rm -rf "$OUT/include" "$OUT/obj" "$OUT/libuv.a"
cp -R "$UV/include" "$OUT/include"
mkdir -p "$OUT/obj/unix"
CFLAGS="$USE $KERNEL -I$UV/src -D_GNU_SOURCE -std=gnu11 -O2 -g -fvisibility=hidden -Wall -Wextra
	-Wno-unused-parameter -Wstrict-prototypes -ffile-prefix-map=$UV=/usr/src/libuv"
# shellcheck disable=SC2086
printf '%s\n' $COMMON $PLATFORM | nice -n 10 xargs -P "${JOBS:-2}" -I{} \
	"${UV_CC:-$MUSL/nonos-cc}" -c $CFLAGS "$UV/src/{}.c" -o "$OUT/obj/{}.o" 2> "$OUT/build.log" ||
	{ tail -40 "$OUT/build.log" >&2; exit 1; }

# A trap in an object is a call the NONOS C library would never see.
objs="$(find "$OUT/obj" -name '*.o' | sort)"
# shellcheck disable=SC2086
bash "$HERE/check-traps.sh" "$ARCH" $objs
# shellcheck disable=SC2086
llvm-ar rcs "$OUT/libuv.a" $objs
echo "$BACKEND" > "$OUT/backend"
echo "$USE" > "$OUT/cflags"
echo "nonos_node: $OUT/libuv.a for $ARCH, libuv $(sed -n 's/^#define UV_VERSION_\(MAJOR\|MINOR\|PATCH\) //p' \
	"$UV/include/uv/version.h" | paste -sd.), $(wc -w <<< "$objs") objects, none traps, $BACKEND loop"
