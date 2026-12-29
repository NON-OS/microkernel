#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# suite/first_diff.h on this host (first_diff_tests.c), under the address
# and undefined behaviour sanitizers.
#   bash userland/nonos_r/test/first_diff_check.sh [CC]
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
CC="${1:-${CC:-cc}}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
"$CC" -std=c11 -Wall -Wextra -Werror -g -fsanitize=address,undefined -fno-sanitize-recover=all \
	"$HERE/first_diff_tests.c" -o "$WORK/first_diff_tests"
"$WORK/first_diff_tests"
