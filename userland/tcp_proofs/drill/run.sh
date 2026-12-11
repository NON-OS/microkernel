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

# the TCP scripts of the packetdrill (O-N1), read as data by the runner in
# src/drill and played against net.tcp on the host. The scripts are fetched
# by git at their pinned commit and held to one digest over gtests/net/tcp
# (tools/nonos_test262 digest --part gtests/net/tcp); nothing is vendored
# and no packetdrill code is built or linked.
#
#   userland/tcp_proofs/drill/run.sh OUT
#
# The stack runs as it ships: the capsule default normalised-syn profile.
# OUT/report.txt holds one line per script: PASS, PASS-FIELDS (TCP fields
# match, the stack chose its own window or options), FAIL, or N/A with the
# reason the script cannot apply to net.tcp. N/A never counts as a pass.
# DRILL_FETCH_ONLY lays the scripts out, the pin checked, and runs nothing.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(mkdir -p "${1:?OUT}" && cd "$1" && pwd)"
COMMIT=165814187bf73e6ae8450f9adad1b5b50b2d9483
DIGEST=f4870e923eb3fe05b7d6005edddf8c268498147f345bd07d3ff2b625f36c531e

SUITE="${DRILL_DIR:-$OUT/packetdrill}"
if [ "$(git -C "$SUITE" rev-parse HEAD 2>/dev/null || true)" != "$COMMIT" ]; then
	rm -rf "$SUITE"; mkdir -p "$SUITE"
	git -C "$SUITE" init -q
	git -C "$SUITE" fetch -q --depth 1 https://github.com/google/packetdrill "$COMMIT"
	git -C "$SUITE" checkout -q FETCH_HEAD
fi
got="$(cd "$ROOT/tools" && python3 -m nonos_test262 digest "$SUITE" --part gtests/net/tcp)"
[ "$got" = "$DIGEST" ] || { echo "run.sh: suite digest $got, not the pinned $DIGEST" >&2; exit 1; }
if [ -n "${DRILL_FETCH_ONLY:-}" ]; then
	echo "run.sh: $SUITE/gtests/net/tcp laid out, not run (DRILL_FETCH_ONLY)"
	exit 0
fi
(cd "$HERE/.." && DRILL_SUITE="$SUITE/gtests/net/tcp" DRILL_REPORT="$OUT/report.txt" \
	cargo test --release --lib --features normalised-syn packetdrill_suite -- --ignored --nocapture) > "$OUT/cargo.out" 2>&1 ||
	{ echo "run.sh: the runner failed; see $OUT/cargo.out" >&2; exit 1; }
tail -n 1 "$OUT/report.txt"
