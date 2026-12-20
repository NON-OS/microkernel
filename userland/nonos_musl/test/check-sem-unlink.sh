#!/usr/bin/env bash
# Test the native semaphore refusal with the pinned name validator.
set -euo pipefail

src="$(cd "${1:?name the pinned musl source directory}" && pwd)"
here="$(cd "$(dirname "$0")" && pwd)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
unlink="$here/../overlay/src/thread/sem_unlink.c"
if [ ! -f "$unlink" ]; then
	unlink="$src/src/thread/sem_unlink.c"
fi
shm="$here/../overlay/src/mman/shm_open.c"
if [ ! -f "$shm" ]; then
	shm="$src/src/mman/shm_open.c"
fi
"${CC:-cc}" -std=c99 -D_GNU_SOURCE -Wall -Wextra -Werror \
	-DMUSL_SHM_SOURCE="\"$shm\"" \
	-DSEM_UNLINK_SOURCE="\"$unlink\"" \
	"$here/sem-unlink.c" -pthread -o "$out/check"
"$out/check"
