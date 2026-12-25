#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# App start to first frame on the host build: for each app, the test
# tests/start_time.rs in its screen proof crate (body in measure.rs here)
# builds the app and paints its first frame at the manifest size, 15 times.
# The first run is the cold start; the other 14 give the warm median.
#
#   tools/app-start/run.sh [--cores "1 8"] [--apps "files settings ..."]
#   tools/app-start/run.sh --count [--apps "..."]
#
# Each core count pins the test with taskset to CPUs 0..N-1. When the host
# has fewer CPUs than asked, the line says how many it had. Paint runs on one
# thread, so a figure that moves with the core count is noise, not speed.
#
# --count runs each test once under callgrind instead and prints the
# instructions its 15 starts took: the same on every run of the same build,
# so it is the figure to compare before and after a change.
set -euo pipefail

cores="1 8" count=0
apps="desktop editor files image_viewer mdview processes settings terminal"
while [ $# -gt 0 ]; do
	case "$1" in
	--cores) cores="$2"; shift 2 ;;
	--apps) apps="$2"; shift 2 ;;
	--count) count=1; shift ;;
	*) echo "unknown argument: $1" >&2; exit 2 ;;
	esac
done

root=$(cd "$(dirname "$0")/../.." && pwd)

if [ "$count" = 1 ]; then
	printf '%-14s %16s\n' app instructions
	for app in $apps; do
		dir="$root/userland/${app}_screen_proofs"
		bin=$(cd "$dir" && cargo test --offline --release --test start_time \
			--no-run 2>&1 | sed -n 's/.*Executable .*(\(.*\))$/\1/p' | tail -1)
		[ -x "$bin" ] || { echo "$app: no test binary" >&2; exit 1; }
		out=$(mktemp)
		(cd "$dir" && valgrind --tool=callgrind --callgrind-out-file="$out" \
			"$bin" --ignored --nocapture >/dev/null 2>&1)
		n=$(callgrind_annotate "$out" | awk '/PROGRAM TOTALS/ {print $1; exit}')
		rm -f "$out"
		printf '%-14s %16s\n' "$app" "$n"
	done
	exit 0
fi
have=$(nproc)
printf '%-14s %5s %10s %10s  %s\n' app cores cold_us warm_us size
for n in $cores; do
	use=$n
	[ "$use" -gt "$have" ] && use=$have
	for app in $apps; do
		dir="$root/userland/${app}_screen_proofs"
		line=$(cd "$dir" && taskset -c "0-$((use - 1))" \
			cargo test --offline -q --release --test start_time \
			-- --ignored --nocapture 2>/dev/null | grep '^START' || true)
		[ -n "$line" ] || { echo "$app: no START line" >&2; exit 1; }
		cold=$(sed 's/.*cold_us=\([0-9]*\).*/\1/' <<<"$line")
		warm=$(sed 's/.*warm_us=\([0-9]*\).*/\1/' <<<"$line")
		size=$(sed 's/.*size=\([0-9x]*\).*/\1/' <<<"$line")
		note=""
		[ "$use" != "$n" ] && note=" (asked $n, host has $have)"
		printf '%-14s %5s %10s %10s  %s%s\n' "$app" "$use" "$cold" "$warm" "$size" "$note"
	done
done
