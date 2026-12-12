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
  python) python3 -m pytest -vv -l -p no:cacheprovider -o faulthandler_timeout=20 -x "$src" ;;
  *) "$out" ;;
esac
rc=$?
printf '\n%s\n' "$line"
exit "$rc"
"#;
