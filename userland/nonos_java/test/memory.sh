#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The commit of patch 0004 (nonosMemory_linux.cpp) run on this Linux host
# against the mmap, munmap and mprotect of the NONOS C library:
#   userland/nonos_java/test/memory.sh WORK
# The two files the patch adds are taken from it as they are; their
# mprotect goes to __nonos_syscall of userland/nonos_musl (memory/route.h).
# The C library is built from its overlay sources with the fake kernel of
# its own tests (userland/nonos_musl/test/fake), whose memory calls are
# answered by memory/kernel.c as the NONOS kernel answers them. commit_test
# must pass, and must fail with the zeroing of a page kept by an uncommit
# taken back out. A prediction from a Linux host, not a run on NONOS.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
[ $# -eq 1 ] || { echo "usage: memory.sh WORK" >&2; exit 2; }
mkdir -p "$1"
WORK="$(cd "$1" && pwd)"
FAKE="$ROOT/userland/nonos_musl/test/fake"
OVERLAY="$ROOT/userland/nonos_musl/overlay"
mkdir -p "$WORK/src" "$WORK/obj"
for f in nonosMemory_linux.hpp nonosMemory_linux.cpp; do
	(cd "$ROOT/tools" && python3 -c '
import sys
from nonos_java.series import added_lines, parts, series
for _, text in series():
    for path, diff, added in parts(text):
        if added and path.endswith("/" + sys.argv[1]):
            print("\n".join(added_lines(diff)))
' "$f") > "$WORK/src/$f"
	[ -s "$WORK/src/$f" ] || { echo "memory.sh: no $f in the series" >&2; exit 1; }
done

# The C library: the sources its fake-kernel tests build sys.c with.
CF=(-g -O1 -include "$FAKE/shim.h" -I"$FAKE/include" -I"$FAKE" -I"$FAKE/sys_include" -DCANCEL_SLICE_MS=2000)
libc=()
for f in sys map protect map_lock map_table futex2 futex_waitv fd sock pipe unix poll spawn locks names timer sig statx cancel_async \
	epoll epoll_calls epoll_wait eventfd hints memlock sysinfo vectored cputime; do
	gcc "${CF[@]}" -c "$OVERLAY/src/nonos/$f.c" -o "$WORK/obj/$f.o"
	libc+=("$WORK/obj/$f.o")
done
gcc -c "$OVERLAY/src/signal/x86_64/__nonos_call_on_stack.s" -o "$WORK/obj/call_on_stack.o"
gcc "${CF[@]}" -c "$FAKE/fake.c" -o "$WORK/obj/fake.o"
objcopy --redefine-sym __nonos_trap=fake_trap "$WORK/obj/fake.o"
gcc "${CF[@]}" -c "$FAKE/fake_list.c" -o "$WORK/obj/fake_list.o"
gcc "${CF[@]}" -c "$FAKE/fake_clock.c" -o "$WORK/obj/fake_clock.o"
gcc "${CF[@]}" -c "$FAKE/fake_futex.c" -o "$WORK/obj/fake_futex.o"
gcc "${CF[@]}" -c "$FAKE/fake_mem.c" -o "$WORK/obj/fake_mem.o"
gcc "${CF[@]}" -c "$FAKE/fake_protect.c" -o "$WORK/obj/fake_protect.o"
gcc "${CF[@]}" -c "$HERE/memory/kernel.c" -o "$WORK/obj/kernel.o"
libc+=("$WORK/obj/call_on_stack.o" "$WORK/obj/fake.o" "$WORK/obj/fake_list.o" "$WORK/obj/fake_clock.o" "$WORK/obj/fake_futex.o" "$WORK/obj/fake_mem.o" "$WORK/obj/fake_protect.o" "$WORK/obj/kernel.o")

run() { # SRC-DIR NAME: commit_test built with the commit of SRC-DIR; its status.
	g++ -std=c++17 -O1 -Wall -Wextra -Werror -include "$HERE/memory/route.h" -I"$1" \
		-c "$1/nonosMemory_linux.cpp" -o "$WORK/obj/commit-$2.o"
	g++ -std=c++17 -O1 -Wall -Wextra -Werror -I"$1" -c "$HERE/memory/commit_test.cpp" -o "$WORK/obj/test-$2.o"
	g++ "$WORK/obj/test-$2.o" "$WORK/obj/commit-$2.o" "${libc[@]}" -lpthread -o "$WORK/commit_test-$2"
	"$WORK/commit_test-$2" > "$WORK/$2.log" 2>&1
}
run "$WORK/src" now || { cat "$WORK/now.log" >&2; echo "memory.sh: commit_test fails" >&2; exit 1; }
passed="$(grep -c '^PASS' "$WORK/now.log")"

# Each part taken back out must fail the test.
revert() { # NAME PYTHON-EXPRESSION-ON-s
	mkdir -p "$WORK/$1"
	cp "$WORK/src/nonosMemory_linux.hpp" "$WORK/$1/"
	python3 -c "import sys; s = open(sys.argv[1]).read(); t = $2; assert t != s; open(sys.argv[2], 'w').write(t)" \
		"$WORK/src/nonosMemory_linux.cpp" "$WORK/$1/nonosMemory_linux.cpp"
	if (run "$WORK/$1" "$1") 2> /dev/null; then echo "memory.sh: commit_test passes with no $1" >&2; exit 1; fi
}
revert zeroing 's.replace("::memset(addr, 0, size);", "")'
echo "memory: commit_test $passed checks pass; with no zeroing it fails"
