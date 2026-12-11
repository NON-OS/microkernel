#!/usr/bin/env bash
# Run every test of a libuv test runner built with the probe C library:
#   run-probe.sh RUN_TESTS CWD SYSCALL_H LOGS [VARIES]
# RUN_TESTS --list names the tests and the helper parts each needs. Each
# test is run as the upstream runner runs it, one process per part
# (RUN_TESTS TEST PART): the helpers first, then the test itself, for at
# most PROBE_TIMEOUT seconds (30), in CWD, which holds test/fixtures. LOGS
# gets what each test printed (NAME.out, NAME.err). Prints the record: a
# summary line, then the tests that did not pass by verdict (FAIL, TIMEOUT,
# SKIP: the verdict of a test for leaving itself out), then each call the
# probe refused or left unanswered, by name (SYSCALL_H is the bits/syscall.h
# of the C library), with how many tests made it.
set -uo pipefail
BIN="$1" SYSCALL_H="$3" LOGS="$4" VARIES="${5:-/dev/null}"
cd "$2" || exit 1
pass=0 total=0
: > "$LOGS/verdicts"
: > "$LOGS/calls"
while read -r name rest; do
	total=$((total + 1))
	helpers="$(sed -n 's/^(helpers: \(.*\))$/\1/p' <<< "$rest")"
	pids=""
	for h in $helpers; do
		"$BIN" "$name" "$h" > /dev/null 2>> "$LOGS/$name.err" &
		pids="$pids $!"
	done
	[ -z "$pids" ] || sleep 0.25
	timeout -k 2 "${PROBE_TIMEOUT:-30}" "$BIN" "$name" "$name" > "$LOGS/$name.out" 2>> "$LOGS/$name.err"
	rc=$?
	# shellcheck disable=SC2086
	[ -z "$pids" ] || { kill $pids 2> /dev/null; wait $pids 2> /dev/null; }
	if grep -qx -- "$name" "$VARIES"; then rc=varies; fi
	case "$rc" in
		varies) echo "VARIES $name" >> "$LOGS/verdicts" ;;
		0) pass=$((pass + 1)) ;;
		7) echo "SKIP $name" >> "$LOGS/verdicts" ;;
		124|137) echo "TIMEOUT $name" >> "$LOGS/verdicts" ;;
		*) echo "FAIL $name" >> "$LOGS/verdicts" ;;
	esac
	grep -ho -E '^(refused|unanswered) [0-9]+' "$LOGS/$name.err" | sort -u >> "$LOGS/calls"
done < <("$BIN" --list 2> /dev/null)
[ "$total" -gt 0 ] || { echo "run-probe: $BIN --list names no test" >&2; exit 1; }
echo "$pass of $total pass, $(grep -c ^FAIL "$LOGS/verdicts") fail, $(grep -c ^TIMEOUT "$LOGS/verdicts") time out," \
	"$(grep -c ^SKIP "$LOGS/verdicts") skip themselves, $(grep -c ^VARIES "$LOGS/verdicts") not judged"
for verdict in FAIL TIMEOUT SKIP VARIES; do
	awk -v v="$verdict" '$1 == v {print $2}' "$LOGS/verdicts" | sort | fmt -w 96 | sed "s/^/$verdict /"
done
sort "$LOGS/calls" | uniq -c | while read -r count kind nr; do
	echo "$kind $(awk -v nr="$nr" '$1 == "#define" && $3 == nr && sub(/^__NR_/, "", $2) {print $2; exit}' \
		"$SYSCALL_H") in $count tests"
done | sort
