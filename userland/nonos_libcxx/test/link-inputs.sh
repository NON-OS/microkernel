#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Collect per-case rows in bounded batches. Give the compiler a response file
# so the full suite fits even when its object paths exceed the argument limit.
set -euo pipefail
export LC_ALL=C

objects=$1
results=$2
find "$objects" -type f -name '*.line' -exec cat {} + | sort > "$results"
[ -s "$results" ] || { echo "build-libcxx-test: no case compiled" >&2; exit 1; }

for object in "$objects"/*.o; do
	escaped="${object//\\/\\\\}"
	printf '"%s"\n' "${escaped//\"/\\\"}"
done > "$objects/link.rsp"
