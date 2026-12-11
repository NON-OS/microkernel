#!/usr/bin/env bash
# Which Linux calls a Zig program built with the patched library asks the
# NONOS C library for, checked on this host:
#   probe.sh NONOS_ZIG_OUT FILE.zig WORK
# The program is linked with a __nonos_syscall that forwards to this host
# only the calls userland/nonos_musl/overlay/src/nonos has a case for, and
# answers every other one ENOSYS, naming it. Prints the program output; the
# unanswered calls go to WORK/unanswered.
set -euo pipefail
OUT="$1" SRC="$2" WORK="$3"
HERE="$(cd "$(dirname "$0")" && pwd)"
CASES="$HERE/../../nonos_musl/overlay/src/nonos"
ZIG="$(sed -n 's/^"\(.*\/zig\)" build-obj.*/\1/p' "$OUT/nonos-zig")"
{
	printf '#include <errno.h>\n#include <stdio.h>\n#include <unistd.h>\n#include <sys/syscall.h>\n'
	printf 'static const long answered[] = {\n'
	grep -ho 'case SYS_[a-z0-9_]*' "$CASES"/*.c | sed 's/case //' | sort -u |
		while read -r s; do printf '#ifdef %s\n\t%s,\n#endif\n' "$s" "$s"; done
	cat <<'C'
};
long __nonos_syscall(long n, long a, long b, long c, long d, long e, long f)
{
	for (unsigned i = 0; i < sizeof answered / sizeof *answered; i++)
		if (answered[i] == n) {
			long r = syscall(n, a, b, c, d, e, f);
			return r < 0 ? -errno : r;
		}
	fprintf(stderr, "unanswered %ld\n", n);
	return -ENOSYS;
}
C
} > "$WORK/shim.c"
ZIG_GLOBAL_CACHE_DIR="$OUT/cache" ZIG_LOCAL_CACHE_DIR="$OUT/cache" "$ZIG" build-exe \
	--zig-lib-dir "$OUT/lib" -target x86_64-linux-musl -lc "$SRC" "$WORK/shim.c" -femit-bin="$WORK/probe"
# Bounded: a program left without an answer may wait for ever, and the
# call it was refused is named on stderr before it does.
timeout 120 "$WORK/probe" 2> "$WORK/probe.err" || true
grep '^unanswered ' "$WORK/probe.err" | sort -u > "$WORK/unanswered" || true
