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
# third_party/minimp3 is the bytes its PROVENANCE.md pins (NKA-2026-067):
# upstream ca7c706 with two security lines, and the minimp3.c of this tree.
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"
dir=third_party/minimp3
want="$(sed -n '/^```$/,/^```$/p' "$dir/PROVENANCE.md" | grep -E '^[0-9a-f]{64}  ')"
[ -n "$want" ] || { echo "no pinned hashes in $dir/PROVENANCE.md" >&2; exit 1; }
if ! (cd "$dir" && printf '%s\n' "$want" | sha256sum --check --quiet); then
    echo "third_party/minimp3 differs from the hashes PROVENANCE.md pins" >&2
    exit 1
fi
echo "ok minimp3 matches its pin"
