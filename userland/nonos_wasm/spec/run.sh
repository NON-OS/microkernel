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

# The WebAssembly core spec tests (O-R7), driven as wasm3 drives them:
# wasm3 v0.5.0 test/run-spec-test.py over the wasm-core-testsuite tag
# opam-1.1.1, talking to `wasm --repl`. Every download is held to its pin:
# the driver and its helper by sha256 (each also the v0.5.0 tag git blob),
# the suite fetched by git at its commit and held to one digest over core/
# (tools/nonos_test262 digest --part core).
#
#   userland/nonos_wasm/spec/run.sh WASM OUT
#
# WASM is the runtime to test: the host build for the Linux baseline
# (NONOS_CC=cc userland/nonos_wasm/build.sh), the same `wasm` on NONOS.
# OUT/run/test/spec-test.log holds one line per assertion, "source |
# call => OK" or "FAIL"; `cd tools && python3 -m nonos_wasm_spec compare
# LINUX_LOG NONOS_LOG` holds two runs together by name. WASM_SPEC_FETCH_ONLY
# lays everything out, each pin checked, and runs nothing.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
WASM="$(cd "$(dirname "${1:?WASM}")" && pwd)/$(basename "$1")"
OUT="$(mkdir -p "${2:?OUT}" && cd "$2" && pwd)"
TAG="https://raw.githubusercontent.com/wasm3/wasm3/v0.5.0"
FILES=(
	"run-spec-test.py $TAG/test/run-spec-test.py de7c664d08806a4bf5115d8359dcfa97847e598c120595e0a04fb36b5dfd84ba"
	"testutils.py $TAG/extra/testutils.py 8edf61f67fcd1b622eabc0418cdd8220732129c7b5e2365f07c8c49adc36d018"
)
SPEC=opam-1.1.1
SUITE_COMMIT=e7bc24f073abb209d28832ce3ebd49b35d8aa7a3
SUITE_DIGEST=182db89501180484b525a5f87eb8625121fd30e2c350a8558d517a3bf36ec1a8

DL="${WASM_SPEC_DIR:-$OUT/dl}"
mkdir -p "$DL"
for f in "${FILES[@]}"; do
	read -r name url sum <<< "$f"
	[ -f "$DL/$name" ] || { curl -fsSL --retry 5 --retry-delay 10 -o "$DL/$name.part" "$url"; mv "$DL/$name.part" "$DL/$name"; }
	echo "$sum  $DL/$name" | sha256sum -c --quiet -
done
SUITE="$DL/suite"
if [ "$(git -C "$SUITE" rev-parse HEAD 2>/dev/null || true)" != "$SUITE_COMMIT" ]; then
	rm -rf "$SUITE"; mkdir -p "$SUITE"
	git -C "$SUITE" init -q
	git -C "$SUITE" fetch -q --depth 1 https://github.com/wasm3/wasm-core-testsuite "$SUITE_COMMIT"
	git -C "$SUITE" checkout -q FETCH_HEAD
fi
got="$(cd "$ROOT/tools" && python3 -m nonos_test262 digest "$SUITE" --part core)"
[ "$got" = "$SUITE_DIGEST" ] || { echo "run.sh: suite digest $got, not the pinned $SUITE_DIGEST" >&2; exit 1; }

# the layout of wasm3: the driver in test/, its helper in extra/, the suite
# in test/.spec-<tag>/core, and the log of the run beside the driver.
RUN="$OUT/run"
rm -rf "$RUN"; mkdir -p "$RUN/test/.spec-$SPEC" "$RUN/extra"
cp "$DL/run-spec-test.py" "$RUN/test/"
cp "$DL/testutils.py" "$RUN/extra/"
cp -R "$SUITE/core" "$RUN/test/.spec-$SPEC/core"
if [ -n "${WASM_SPEC_FETCH_ONLY:-}" ]; then
	echo "run.sh: $RUN laid out, not run (WASM_SPEC_FETCH_ONLY)"
	exit 0
fi
(cd "$RUN/test" && python3 run-spec-test.py --spec "$SPEC" --exec "$WASM --repl" -s) > "$OUT/spec.out" 2>&1 ||
	echo "run.sh: the driver reports failures; see $OUT/spec.out" >&2
[ -s "$RUN/test/spec-test.log" ] || { echo "run.sh: no spec-test.log" >&2; exit 1; }
echo "run.sh: $RUN/test/spec-test.log ($(wc -l < "$RUN/test/spec-test.log") assertions)"
