#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Checks the Markdown pages changed since a base commit against
# docs/contributing/writing-documentation.md: no filler phrases, no first
# person, and no page over 250 lines unless it is a README
# or the changelog of a release (CHANGELOG-*.md), a record of the release and not
# a topic page; the wording rules hold for both.
#
#   nonos-ci/check-docs.sh [base]      (default: origin/main)
set -euo pipefail

base="${1:-origin/main}"
cd "$(git rev-parse --show-toplevel)"

# The generated reference matches abi/, the capsule table and the Terminal
# help tables it is built from, whatever the unit changed (tools/doc_ref/README.md).
if ! python3 tools/doc_ref/doc_ref.py --check; then
    echo "check-docs: FAIL, the generated reference is stale"
    exit 1
fi
# Every driver row of the hardware matrix matches the Standard image
# (tools/matrix_check/README.md).
if ! python3 tools/nonos-gate-count --check; then
    echo "check-docs: FAIL, README or the release notes part from the gate pages on the count of rows"
    exit 1
fi
if ! python3 tools/matrix_check/matrix_check.py; then
    echo "check-docs: FAIL, the hardware matrix and the Standard image disagree"
    exit 1
fi
mapfile -t pages < <(git diff --no-renames --name-only --diff-filter=AM "$base" -- '*.md')
if [ "${#pages[@]}" -eq 0 ]; then
    echo "check-docs: no changed pages since $base"
    exit 0
fi

filler='\b(delve[sd]?|dive into|seamless(ly)?|robust(?!(?: list| futex|-detach|[\w -]*mutex))|leverag(e|es|ed|ing)|utiliz(e|es|ed|ing)|cutting-edge|state-of-the-art|pivotal|holistic|it is (important|worth) (to note|noting)|in (summary|conclusion)|stands as|serves as a testament|plays a (key|crucial|vital) role)\b'
voice='\b(we|our|us(?= to| a | the ))\b'

fail=0
for page in "${pages[@]}"; do
    [ -f "$page" ] || continue
    # The pages that state the rules quote what the rules keep out.
    case "$page" in docs/contributing/writing-documentation.md|tools/doc_audit/README.md) continue ;; esac
    case "$page" in docs/contributing/code-style-ui-copy.md) continue ;; esac
    # Upstream sources are kept as their authors wrote them; the standard is
    # for the pages of NONOS (tools/doc_audit/doc_audit.py skips them too).
    case "$page" in */upstream-src/*) continue ;; esac
    if grep -nPi "$filler" "$page" >/tmp/check-docs.$$ 2>/dev/null; then
        sed "s|^|$page: filler: |" /tmp/check-docs.$$
        fail=1
    fi
    if grep -nPi "$voice" "$page" >/tmp/check-docs.$$ 2>/dev/null; then
        sed "s|^|$page: first person: |" /tmp/check-docs.$$
        fail=1
    fi
    lines=$(wc -l <"$page")
    name="$(basename "$page")"
    if [ "$lines" -gt 250 ] && [ "$name" != "README.md" ] && [[ "$name" != CHANGELOG-*.md ]]; then
        echo "$page: $lines lines; split it (index page plus topic pages)"
        fail=1
    fi
done
rm -f /tmp/check-docs.$$

# Each code citation on a line the unit adds holds: the file, the line and
# the name it cites (tools/doc_cite/README.md).
if ! python3 tools/doc_cite/doc_cite.py --changed "$base"; then
    fail=1
fi

if [ "$fail" -ne 0 ]; then
    echo "check-docs: FAIL (see docs/contributing/writing-documentation.md)"
    exit 1
fi
echo "check-docs: ${#pages[@]} changed pages pass"
