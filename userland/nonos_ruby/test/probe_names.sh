#!/usr/bin/env bash
# The calls a probe log names after WORD (unanswered or refused), each once,
# by the name the C library headers give its number on x86_64:
#   probe_names.sh LOG WORD
set -euo pipefail
LOG="$1" WORD="$2"
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl}"
awk -v word="$WORD" '$1 == word {print $2}' "$LOG" | sort -un | while read -r n; do
	awk -v n="$n" '$1 == "#define" && $3 == n && sub(/^__NR_/, "", $2) {print $2; exit}' \
		"$MUSL/sysroot/include/bits/syscall.h"
done
