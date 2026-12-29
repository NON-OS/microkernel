#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The ruby-test runner checked on this Linux host, over the fixture
# (fixture/): every verdict, skip, timeout and the crash of a case that
# ends the runner, recorded on the resume; one the watch ends (watch.rb)
# when it defers its limit; a core constant an assertion
# removes, put back; a Ractor an assertion leaves running, which ends the batch; the done mark; a start at case N; batches; a start the
# runner does not take; a place it cannot keep. Then the pack: what unpack.h
# writes from pack.c is what pack.py lays out, a second run writes nothing,
# and a broken pack is refused.
#   bash userland/nonos_ruby/suite/check.sh [ruby]
# The ruby (HOST_RUBY, default target/ruby/host/inst/bin/ruby) need not be
# the pinned release: this checks the runner, not CRuby. The tree it reads
# test/unit from is the pinned one (tools/nonos_ruby).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
RUBY="${1:-${HOST_RUBY:-$ROOT/target/ruby/host/inst/bin/ruby}}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
fail() { echo "ruby-test runner check: $*" >&2; exit 1; }
"$RUBY" "$HERE/../test/pace_check.rb" || fail "records past the pace of the serial console"
"$RUBY" "$HERE/../test/btest_stream_check.rb" || fail "a case writes to the error stream of the runner"
SRC="$(cd "$ROOT/tools" && python3 -m nonos_ruby "$ROOT/target/ruby" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"

# The fixture as a tree, with the test/unit of the pinned one.
mkdir -p "$WORK/src/tool" "$WORK/suite"
cp -R "$HERE/fixture/bootstraptest" "$HERE/fixture/test" "$WORK/src/"
cp -R "$SRC/tool/lib" "$WORK/src/tool/"
cp "$HERE"/*.rb "$HERE/fixture/cases.txt" "$WORK/suite/"
pack() { (cd "$ROOT/tools" && python3 -m nonos_ruby.pack "$@" --src "$WORK/src" --suite "$WORK/suite") > /dev/null; }
pack "$WORK/tmp/ruby-test" --lay

records() { grep -E '^(RUN|PASS|FAIL|CRASH|TIMEOUT|SKIP|BATCH|SUMMARY|ruby-test:)' "$WORK/log"; }
run() { # ARGS...: one start of the runner, its records added to the log
	(cd "$WORK/tmp/ruby-test" && RUBY_TEST_ROOT="${PLACE:-$WORK/tmp}" env -u PATH timeout -s KILL 60 "$RUBY" --disable-gems -EUTF-8 \
		-Itool/lib -Itest/lib suite/driver.rb "$@") >> "$WORK/log" 2>> "$WORK/err" || true
}
export RUBY_TEST_BATCH=1000 RUBY_TEST_UNIT_SECONDS=2 RUBY_TEST_GRACE_SECONDS=1
run
[ ! -e "$WORK/tmp/ruby-test.done" ] || fail "the run ended with no crash"
run resume
run resume
run resume
run resume
RUBY_TEST_BATCH=0 run 24
[ ! -e "$WORK/tmp/ruby-test.done" ] || fail "a new run kept the done mark of the last"
RUBY_TEST_BATCH=0 run resume
RUBY_TEST_BATCH=0 run resume
run resume
run 99
touch "$WORK/not-a-dir"
PLACE="$WORK/not-a-dir" run resume
records > "$WORK/records"
diff -u "$HERE/fixture/records.expected" "$WORK/records" || fail "other records"
[ -e "$WORK/tmp/ruby-test.done" ] || fail "no done mark"
grep -q "^ *fail TestRunnerCheckB#test_fail: " "$WORK/log" || fail "the failed test is not named"

# The pack, written by unpack.h from pack.c, as pack.py lays it out.
pack "$WORK/fixture.pack"
cc -O1 -Wall -Werror -DRUBY_TEST_PACK="\"$WORK/fixture.pack\"" -o "$WORK/unpack" \
	"$HERE/fixture/unpack_check.c" "$HERE/pack.c"
[ "$("$WORK/unpack" "$WORK/out")" = unpacked ] || fail "the pack was not written"
diff -r "$WORK/tmp/ruby-test" "$WORK/out" || fail "the pack wrote other files"
touch -d @0 "$WORK/out/suite/driver.rb"
"$WORK/unpack" "$WORK/out" > /dev/null
[ "$(stat -c %Y "$WORK/out/suite/driver.rb")" = 0 ] || fail "a file with the carried bytes was written again"
for broken in truncated magic escape; do
	python3 "$HERE/fixture/broken.py" "$broken" "$WORK/fixture.pack" "$WORK/broken.pack"
	cc -O1 -DRUBY_TEST_PACK="\"$WORK/broken.pack\"" -o "$WORK/unpack-broken" \
		"$HERE/fixture/unpack_check.c" "$HERE/pack.c"
	out="$("$WORK/unpack-broken" "$WORK/b-$broken" || true)"
	[ "$out" = "refused: Invalid argument" ] || fail "a $broken pack was not refused: $out"
done
[ ! -e "$WORK/escaped" ] || fail "a name with .. was written outside the directory"
echo "ruby-test runner check: $(grep -c . "$HERE/fixture/records.expected") records as expected, pack written and broken packs refused"
