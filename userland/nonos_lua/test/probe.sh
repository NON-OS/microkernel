#!/usr/bin/env bash
# Which Linux calls a program asks of its C library that the NONOS C
# library has no case for, checked on this host:
#   probe.sh WORK PROGRAM [ARGS]
# PROGRAM is a static program on the stock C library (host-musl.sh), so the
# calls it makes are the ones the NONOS C library is asked in its place.
# It runs under probe.c, which holds it to what the cases of
# userland/nonos_musl/overlay/src/nonos answer (rules.h): a call with no
# case is not made and answers ENOSYS; a call whose whole case is `return
# -ENOSYS`, a clock that is not kept and a mapping of a file are not made
# and answer the errno of the C library; every other call goes through to
# Linux. The program output is this output and its exit code this exit
# code. WORK/unanswered gets the calls with no case, one `NUMBER NAME
# COUNT` a line, and WORK/refused the refusals, one `NAME ERRNO COUNT` a
# line. Any other argument a case refuses on NONOS is not seen: the probe
# is a prediction of a booted run, never the evidence of one.
# NONOS_PROBE_LIBRARY=1 builds in the clone and mprotect rules of
# rules_library.h, which follow the C library past its cases.
set -euo pipefail
WORK="$1"
shift
HERE="$(cd "$(dirname "$0")" && pwd)"
CASES="$HERE/../../nonos_musl/overlay/src/nonos"
if [ ! -x "$WORK/probe" ]; then
	# The refusal of a file mapping and the clocks kept, which rules.h copies, are still in map_file.c and cputime.c.
	for line in 'if ((flags & MAP_TYPE) != MAP_PRIVATE || (prot & PROT_EXEC)) return -ENODEV;' \
		'case CLOCK_PROCESS_CPUTIME_ID: which = CPU_TIME_PROCESS; break;' \
		'case CLOCK_THREAD_CPUTIME_ID:  which = CPU_TIME_THREAD; break;'; do
		grep -qF "$line" "$CASES/map_file.c" "$CASES/cputime.c" || { echo "probe: map_file.c and cputime.c no longer have: $line (test/rules.h copies it)" >&2; exit 2; }
	done
	# And the two of rules_library.h, when NONOS_PROBE_LIBRARY=1 builds them in.
	LIBRARY=()
	if [ "${NONOS_PROBE_LIBRARY:-0}" = 1 ]; then
		LIBRARY=(-DPROBE_LIBRARY)
		for line in 'if (!(flags & CLONE_VM) || (flags & CLONE_VFORK)) return -ENOSYS;' \
			'if (prot & ~(RWX | PROT_SEM)) return -EINVAL;' \
			'if ((prot & PROT_EXEC) && __nonos_map_find(addr, pages, &old, &origin) && old == PROT_NONE)'; do
			grep -qF "$line" "$CASES/protect.c" "$CASES/../thread/clone.c" ||
				{ echo "probe: protect.c and clone.c no longer have: $line (test/rules_library.h copies it)" >&2; exit 2; }
		done
	fi
	# Each case label with the first statement under it: a bare refusal or work.
	sed 's|/\*.*\*/||; s|//.*||' "$CASES"/*.c | awk '
		/^[ \t]*(#|default:|$)/ { next }
		{
			rest = $0
			while (match(rest, /case SYS_[a-z0-9_]*:/)) {
				held = held " " substr(rest, RSTART + 5, RLENGTH - 6)
				rest = substr(rest, RSTART + RLENGTH)
			}
			gsub(/[ \t]/, "", rest)
			if (held == "" || rest == "") next
			count = split(held, names, " ")
			for (i = 1; i <= count; i++) print (rest == "return-ENOSYS;" ? "refused" : "answered"), names[i]
			held = ""
		}' | sort -u > "$WORK/cases"
	for kind in answered refused; do
		printf 'static const long %s[] = {\n' "$kind"
		awk -v kind="$kind" '$1 == kind {printf "#ifdef %s\n\t%s,\n#endif\n", $2, $2}' "$WORK/cases"
		printf '\t-1\n};\n'
	done > "$WORK/answered.h"
	sed -i '1i #include <sys/syscall.h>' "$WORK/answered.h"
	cc -O2 -Wall -Wextra -Werror ${LIBRARY[@]+"${LIBRARY[@]}"} -I "$WORK" -I "$HERE" -o "$WORK/probe" "$HERE/probe.c"
	# The names of the host numbers, for the list of calls left unanswered.
	printf '#include <sys/syscall.h>\n' | cc -E -dM - |
		awk '$1 == "#define" && $2 ~ /^__NR_/ && $3 ~ /^[0-9]+$/ {sub(/^__NR_/, "", $2); print $3, $2}' |
		sort -n > "$WORK/names"
fi
code=0
"$WORK/probe" "$WORK/probe.log" "$@" || code=$?
name() { awk -v n="$1" '$1 == n {print $2}' "$WORK/names" | head -1; }
awk '$1 == "unanswered" {print $2}' "$WORK/probe.log" | sort -n | uniq -c | while read -r count number; do
	echo "$number $(name "$number") $count"
done > "$WORK/unanswered"
awk '$1 == "refused" {print $2, $3}' "$WORK/probe.log" | sort -n | uniq -c | while read -r count number errno; do
	echo "$(name "$number") $errno $count"
done > "$WORK/refused"
exit $code
