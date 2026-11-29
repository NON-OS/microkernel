#!/usr/bin/env bash
# Run a libc-test runner on this host until it reaches its summary, resuming
# after each test that kills the process and after each batch. For a baseline
# against stock musl.
set -u
bin="$1"; log="$2"; : > "$log"; rm -f /tmp/libc-test.at /tmp/libc-test.done
for i in $(seq 1 200); do
	timeout 600 "$bin" resume >> "$log" 2>&1
	echo "EXIT $?" >> "$log"
	grep -q '^SUMMARY' "$log" && break
done
