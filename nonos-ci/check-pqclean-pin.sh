#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

set -euo pipefail

PIN_FILE='third_party/pqclean/PROVENANCE.md'
EXPECTED='0fd27931b0d2587e95c0715c2d9065a07dcc7304'

if [ ! -f "${PIN_FILE}" ]; then
    echo "missing ${PIN_FILE}" >&2
    exit 1
fi

if ! grep -qE "^PQCLEAN_TREE_SHA=${EXPECTED}\$" "${PIN_FILE}"; then
    echo "${PIN_FILE} does not declare PQCLEAN_TREE_SHA=${EXPECTED}" >&2
    exit 1
fi

# The listing of every vendored file with its blob hash, hashed once.
# PROVENANCE.md carries the pin and is left out. .gitattributes is listed with
# the hash of its upstream text: the nix static lane comments out its [attr]
# macro line before committing a throwaway tree, because git 2.55 refuses a
# macro outside the top level (tools/nix/checks.nix, gitTree). That one edit
# is undone here before hashing, so the pin holds in that lane too, and any
# other change to the file still moves it.
ATTRS='third_party/pqclean/.gitattributes'
attrs_blob="$(git show "HEAD:${ATTRS}" 2>/dev/null | sed 's/^# \[attr\]/[attr]/' | git hash-object --stdin 2>/dev/null || true)"
if [ -z "${attrs_blob}" ]; then
    echo "cannot read ${ATTRS} at HEAD" >&2
    exit 1
fi
ACTUAL="$(git ls-tree -r HEAD third_party/pqclean 2>/dev/null \
    | grep -v 'third_party/pqclean/PROVENANCE.md' \
    | awk -v f="${ATTRS}" -v h="${attrs_blob}" -F '\t' '$2 == f { split($1, m, " "); $1 = m[1] " " m[2] " " h } { print $1 "\t" $2 }' \
    | git hash-object --stdin 2>/dev/null || true)"

if [ -z "${ACTUAL}" ]; then
    echo "cannot resolve git tree hash for third_party/pqclean" >&2
    exit 1
fi

if [ "${ACTUAL}" != "${EXPECTED}" ]; then
    echo "pqclean tree drift:" >&2
    echo "  expected ${EXPECTED}" >&2
    echo "  actual   ${ACTUAL}" >&2
    echo "if intentional, update PQCLEAN_TREE_SHA in ${PIN_FILE} and this script" >&2
    exit 1
fi

echo "ok pqclean tree hash matches pin (${EXPECTED})"
