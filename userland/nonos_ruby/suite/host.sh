#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The Linux reference of ruby-test: the runner (driver.rb) and the files it
# carries, run by a ruby of the pinned release built for this Linux host,
# on the library of that ruby:
#   bash userland/nonos_ruby/suite/host.sh [host-ruby] > userland/nonos_ruby/test/ruby-test.expected
# host-ruby defaults to HOST_RUBY, else the ruby userland/nonos_ruby/build.sh
# builds from the unpatched tree (target/ruby/host/inst/bin/ruby). The
# runner is started again with `resume` after a case that ends it, as the
# steps file does on NONOS, until its summary. Prints the verdicts, the
# skips and the summary; the progress goes to the standard error.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
HOSTRUBY="${1:-${HOST_RUBY:-$ROOT/target/ruby/host/inst/bin/ruby}}"
fail() { echo "nonos_ruby suite host: $*" >&2; exit 1; }
want="$(cd "$ROOT/tools" && python3 -c 'from nonos_ruby import pins; print(pins.VERSION)')"
have="$("$HOSTRUBY" -e 'print RUBY_VERSION')" || fail "$HOSTRUBY does not run"
[ "$have" = "$want" ] || fail "$HOSTRUBY is ruby $have, not the pinned $want"
SRC="$(cd "$ROOT/tools" && python3 -m nonos_ruby "$ROOT/target/ruby" \
	--cache "${NONOS_SRC_CACHE:-$ROOT/target/src-cache}")"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
(cd "$ROOT/tools" && python3 -m nonos_ruby.pack "$WORK/ruby-test" --src "$SRC" --suite "$HERE" --lay) >&2
unset RUBYOPT RUBYLIB LC_ALL LC_CTYPE
export LANG=C RUBY_TEST_ROOT="$WORK" RUBY_TEST_BATCH="${RUBY_TEST_BATCH:-100000}"
cd "$WORK/ruby-test"
how=0
for round in $(seq 1 "${ROUNDS:-40}"); do
	echo "nonos_ruby suite host: round $round, ruby-test $how" >&2
	"$HOSTRUBY" --disable-gems -EUTF-8 -Itool/lib -Itest/lib suite/driver.rb $how >> "$WORK/log" 2>> "$WORK/err" || true
	[ ! -e "$WORK/ruby-test.done" ] || break
	how=resume
done
[ -e "$WORK/ruby-test.done" ] || { tail -n 20 "$WORK/err" >&2; fail "no summary after $round rounds"; }
grep -E '^(PASS|FAIL|CRASH|TIMEOUT|SKIP|SUMMARY) ' "$WORK/log"
