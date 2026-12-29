#!/usr/bin/env bash
# Build libc-test (https://repo.or.cz/libc-test.git) for NONOS as one program.
#
# libc-test runs each test as its own process under a forking runner. NONOS
# has no fork, and every program it runs is a signed capsule, so the tests are
# linked into one binary instead: the main of each test is renamed, every other
# symbol it defines is made local (tests share helper names), and runner.c
# calls them in turn, printing RUN/PASS/FAIL/SKIP lines and a summary.
#
#   build-libc-test.sh <libc-test checkout> <out-dir>
# Needs target/nonos_musl (userland/nonos_musl/build.sh) first.
set -euo pipefail
export LC_ALL=C
LT="$(cd "$1" && pwd)"
OUT="$(mkdir -p "$2" && cd "$2" && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
CC="${LIBC_TEST_CC:-$ROOT/target/nonos_musl/nonos-cc}"
OBJ="$OUT/obj"
rm -rf "$OBJ"; mkdir -p "$OBJ"
failures="$OUT/build-failures.txt"
: > "$failures"

# Tests that need what a static NONOS program cannot have, each with why.
# They are listed in the run as SKIP with the same reason.
cat > "$OUT/skips.txt" <<'SKIPS'
functional/dlopen               no dynamic loader: NONOS programs are static
functional/tls_align_dlopen     no dynamic loader: NONOS programs are static
functional/tls_init_dlopen      no dynamic loader: NONOS programs are static
regression/tls_get_new-dtv      no dynamic loader: NONOS programs are static
functional/tls_align            links a shared object (tls_align_dso): NONOS programs are static
SKIPS

# Tests that run and are known to fail on NONOS, each with why. They run, as
# the rest do, and the run lists them as KNOWN with the reason; each ends its
# batch, as a test that fills memory does, so one that ends the process takes
# the time of no other test with it.
cat > "$OUT/known.txt" <<'KNOWN'
functional/vfork                no fork: NONOS starts a program from its signed files and never copies a running one
functional/popen                the shell has no kill, and no signal reaches a native process from another
functional/ipc_msg              no SysV IPC: msgget is ENOSYS, as NONOS shares no memory between processes (docs/mapping.md)
functional/ipc_sem              no SysV IPC: semget is ENOSYS, as NONOS shares no memory between processes (docs/mapping.md)
functional/ipc_shm              no SysV IPC: shmget is ENOSYS, as NONOS shares no memory between processes (docs/mapping.md)
KNOWN

CFLAGS=(-O1 -g0 -std=c99 -D_XOPEN_SOURCE=700 -D_GNU_SOURCE -I"$LT/src/common"
	"-ffile-prefix-map=$LT=libc-test" "-ffile-prefix-map=$HERE=nonos_musl/test" -w -fno-builtin)
for c in print rand mtest path utf8 memfill vmfill fdfill setrlim; do
	"$CC" "${CFLAGS[@]}" -Dsetrlimit=t_setrlimit -c "$LT/src/common/$c.c" -o "$OBJ/common_$c.o"
done

# A test that ends by calling exit() reports that status to the runner,
# which goes on with the next test; fork() reports ENOSYS, as it does on
# NONOS (runner.c), and so does the exec family. Without this one test
# exit() ended the whole run.
TEST_DEFS=(-Dexit=t_exit -D_exit=t__exit -D_Exit=t__exit -Dabort=t_abort -Dfork=t_fork -Dsetrlimit=t_setrlimit
	-Dexecl=t_execl -Dexecle=t_execle -Dexeclp=t_execl -Dexecv=t_execv -Dexecve=t_execve -Dexecvp=t_execv -Dfexecve=t_fexecve)
# The tests of NONOS itself (nonos/) come first, at index 0 and on, so a boot
# can start the runner at them (main-stack.steps).
list="$OUT/tests.txt"; : > "$list"
for from in "$HERE/nonos" "$LT"/src/functional "$LT"/src/regression "$LT"/src/math; do
	dir="$(basename "$from")"
	for src in "$from"/*.c; do
		name="$dir/$(basename "$src" .c)"
		case "$name" in *_dso) continue ;; esac
		[ -f "${src%.c}.mk" ] && grep -q "dso\|dlopen" "${src%.c}.mk" 2>/dev/null && [ "$name" != functional/tls_align ] && [ "$name" != functional/tls_init ] && continue
		if grep -q "^$name " "$OUT/skips.txt"; then continue; fi
		id="t_$(echo "$name" | tr '/-' '__')"
		o="$OBJ/$id.o"
		# Compiled as main, so a main that ends without a return returns 0 as
		# C says main does; renamed after, in the object.
		if ! "$CC" "${CFLAGS[@]}" "${TEST_DEFS[@]}" -I"$from" -c "$src" -o "$o.tmp" 2>"$o.err"; then
			echo "$name build-failed" >> "$failures"
			continue
		fi
		"${OBJCOPY:-objcopy}" --redefine-sym main="$id" "$o.tmp" "$o.ren"
		"${OBJCOPY:-objcopy}" --keep-global-symbol="$id" "$o.ren" "$o"
		rm -f "$o.tmp" "$o.ren" "$o.err"
		# Its flags (runner.c): 1, it starts threads, and the runner gives it a
		# thread of its own, which it can end if it hangs; 2, it fills memory,
		# address space or descriptors and keeps them, or is a known failure,
		# and its batch ends after it, so the next test starts in a fresh
		# process.
		flags=0; grep -q "pthread_create" "$src" && flags=1
		grep -qE "t_(mem|vm|fd)fill" "$src" && flags=$((flags | 2))
		# A case that sets a limit keeps it, hard limit included (t_setrlimit).
		grep -q "setrlimit" "$src" && flags=$((flags | 2))
		grep -q "^$name " "$OUT/known.txt" && flags=$((flags | 2))
		echo "$name $id $flags" >> "$list"
	done
done

{
	echo '/* generated by build-libc-test.sh */'
	while read -r name id flags; do echo "int $id(int, char **);"; done < "$list"
	echo 'const struct { const char *name; int (*fn)(int, char **); int flags; } t_table[] = {'
	while read -r name id flags; do echo "	{ \"$name\", $id, $flags },"; done < "$list"
	echo '	{ 0, 0, 0 } };'
	echo 'const char *t_skips[][2] = {'
	while read -r name why; do echo "	{ \"$name\", \"$why\" },"; done < "$OUT/skips.txt"
	echo '	{ 0, 0 } };'
	echo 'const char *t_known[][2] = {'
	while read -r name why; do echo "	{ \"$name\", \"$why\" },"; done < "$OUT/known.txt"
	echo '	{ 0, 0 } };'
} > "$OBJ/table.c"
"$CC" "${CFLAGS[@]}" -c "$OBJ/table.c" -o "$OBJ/table.o"
"$CC" "${CFLAGS[@]}" -c "$HERE/runner.c" -o "$OBJ/runner.o"
"$CC" -o "$OUT/libc-test" "$OBJ"/*.o -lm
echo "libc-test: $(wc -l < "$list") tests linked, $(wc -l < "$OUT/skips.txt") skipped, $(wc -l < "$failures") failed to build"
