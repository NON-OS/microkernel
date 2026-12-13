// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The script that builds a test file in the box and then runs it: it
//! compiles the file, prints one line, beginning with a tag only the forge
//! knows, with the status of the compiler, how long it took and the SHA-256 of
//! the source and of what it built, and runs what it built when it built.
//! It prints the line again when the test ends, as the forge keeps only the
//! end of a long output. No program in the box knows the tag, so none can
//! write a line the forge takes for it.
//!
//! A Python test runs with a plugin that bounds each teardown. pytest stops
//! its own dump of hung threads when a test fails, so a test that failed
//! and then hung in the teardown of a fixture left neither its failure nor
//! where it hung, only the time running out (benchmark project 47-calc-rpc,
//! attempt one: a stop that never returned). Past 20 seconds the plugin
//! writes the failures so far and the threads, as the dump does, and ends.

/// Run as `sh -c BUILD build <tag> <target> <source> <rustc>`.
pub(super) const BUILD: &str = r#"tag=$1; target=$2; src=$3; rustc=$4
out=/tmp/build/test
mkdir -p /tmp/build || exit 1
s=$(date +%s%N)
case "$target" in
  c) cc -std=c11 -O1 -o "$out" "$src" -lm ;;
  rust) "$rustc" --edition 2021 --test -o "$out" "$src" ;;
  python) python3 -c 'import marshal, sys
code = compile(open(sys.argv[1], "rb").read(), sys.argv[1], "exec")
open(sys.argv[2], "wb").write(marshal.dumps(code))' "$src" "$out" ;;
  *) false ;;
esac
rc=$?
e=$(date +%s%N)
sum() { h=$(sha256sum "$1" 2>/dev/null | cut -c1-64); echo "${h:--}"; }
built=-
if [ "$rc" = 0 ]; then built=$(sum "$out"); fi
line="$tag $rc $(( (e - s) / 1000000 )) $(sum "$src") $built"
printf '\n%s\n' "$line"
[ "$rc" = 0 ] || exit 1
case "$target" in
  python) cat > /tmp/build/nonos_teardown.py <<'PY'
import faulthandler, os, threading
import pytest

out = os.fdopen(os.dup(2), "w")
failed = []

def pytest_runtest_logreport(report):
    if report.failed:
        failed.append(report.longreprtext)

@pytest.hookimpl(wrapper=True)
def pytest_runtest_teardown(item):
    def hung():
        out.write("".join(f"\n{text}\n" for text in failed))
        out.write(f"\nThe teardown of {item.nodeid} ran past 20 seconds:\n")
        out.flush()
        faulthandler.dump_traceback(file=out)
        os._exit(1)
    timer = threading.Timer(20, hung)
    timer.daemon = True
    timer.start()
    try:
        return (yield)
    finally:
        timer.cancel()
PY
    PYTHONPATH="/tmp/build${PYTHONPATH:+:$PYTHONPATH}" python3 -m pytest -vv -l \
      -p no:cacheprovider -p nonos_teardown -o faulthandler_timeout=20 -x "$src" ;;
  *) "$out" ;;
esac
rc=$?
printf '\n%s\n' "$line"
exit "$rc"
"#;
