#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Checks the Markdown pages changed since a base commit against
# docs/contributing/writing-documentation.md: no filler phrases, no notes
# about process or people, and no page over 250 lines unless it is a README.
#
#   nonos-ci/check-docs.sh [base]      (default: origin/main)
set -euo pipefail

base="${1:-origin/main}"
cd "$(git rev-parse --show-toplevel)"

mapfile -t pages < <(git diff --name-only --diff-filter=AM "$base" -- '*.md')
if [ "${#pages[@]}" -eq 0 ]; then
    echo "check-docs: no changed pages since $base"
    exit 0
fi

filler=''
process=''

fail=0
for page in "${pages[@]}"; do
    [ -f "$page" ] || continue
    # The style guide quotes the phrases it bans.
    [ "$page" = docs/contributing/writing-documentation.md ] && continue
    if grep -nPi "$filler" "$page" >/tmp/check-docs.$$ 2>/dev/null; then
        sed "s|^|$page: filler: |" /tmp/check-docs.$$
        fail=1
    fi
    if grep -nPi "$process" "$page" >/tmp/check-docs.$$ 2>/dev/null; then
        sed "s|^|$page: process or person: |" /tmp/check-docs.$$
        fail=1
    fi
    lines=$(wc -l <"$page")
    if [ "$lines" -gt 250 ] && [ "$(basename "$page")" != "README.md" ]; then
        echo "$page: $lines lines; split it (index page plus topic pages)"
        fail=1
    fi
done
rm -f /tmp/check-docs.$$

if [ "$fail" -ne 0 ]; then
    echo "check-docs: FAIL (see docs/contributing/writing-documentation.md)"
    exit 1
fi
echo "check-docs: ${#pages[@]} changed pages pass"
