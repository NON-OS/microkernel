#!/usr/bin/env bash
# The bootstrap tests of the CRuby release (bootstraptest/) run against the
# NONOS ruby over the probe C library, on this x86_64 Linux host:
#   userland/nonos_ruby/test/btest.sh [nonos_ruby-out]
# The ruby of the build machine runs the upstream runner, which starts the
# probe program (probe.sh) once for each test. Prints the last line of the
# runner (how many tests failed, of how many), the tests that failed, and
# the calls the whole run left unanswered or had refused, by name. A
# prediction of what the NONOS C library is asked, not a run on NONOS: the
# runner log is kept as OUT/btest.out and the probe log as OUT/btest.log.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(cd "${1:-$ROOT/target/nonos_ruby}" && pwd)"
export NONOS_MUSL="${NONOS_MUSL:-$ROOT/target/nonos_musl}"
HOSTRUBY="${HOST_RUBY:-$ROOT/target/ruby/host/inst/bin/ruby}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
grep -q -- "--host=x86_64-unknown-linux-musl" "$OUT/build/config.log" ||
	{ echo "btest: $OUT is not the x86_64 build: nothing here runs another machine" >&2; exit 2; }

# Link the probe program; its one run here only shows it starts.
bash "$HERE/probe.sh" "$OUT" "$WORK" ruby --disable-gems -e 0
LIB="$OUT/install/usr/lib/ruby/$("$HOSTRUBY" -e 'print RbConfig::CONFIG["ruby_version"]')"
: > "$OUT/btest.log"
status=0
NONOS_PROBE_LOG="$OUT/btest.log" "$HOSTRUBY" "$OUT/src/bootstraptest/runner.rb" \
	--ruby="$WORK/ruby-probe --disable-gems -I$LIB -I$LIB/x86_64-linux-musl" \
	--tty=no --color=never -j"${JOBS:-2}" --timeout="${BTEST_TIMEOUT:-60}" > "$OUT/btest.out" 2>&1 || status=$?
tail -n 1 "$OUT/btest.out"
grep -E '^#[0-9]+ ' "$OUT/btest.out" | sed 's/^/failed: /' || true
echo "unanswered: $("$HERE/probe_names.sh" "$OUT/btest.log" unanswered | paste -sd' ' -)"
echo "refused: $("$HERE/probe_names.sh" "$OUT/btest.log" refused | paste -sd' ' -)"
exit $status
