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

# test262 for NONOS (O-R6): QuickJS-ng run-test262 from the release `js`
# is built from (userland/nonos_js/build.sh, v0.15.1), over the test262
# commit that release pins, laid out for a packages drive.
#
#   userland/nonos_js/test262/build.sh OUT [arch]
#
# OUT/bin/run-test262 is built with CC (default target/nonos_musl/nonos-cc,
# or for aarch64 target/nonos_musl-aarch64/nonos-cc; the Linux baseline sets
# the host compiler). Built by a nonos-cc it is held to tools/nonos-native-check: a
# static PIE for arch, every trap in the C library. OUT/drive is the tree of the drive:
# test262/harness and test262/test, and test262.conf as the release ships
# it without its errorfile, so every failure is printed, never only the
# ones the release did not expect. Pack it with tools/nonos-drive-pack.
# On NONOS: run-test262 -c /pkg/test262.conf -d /pkg/test262/test, its
# stdout and stderr in one log; on Linux the same over OUT/drive. Then
# `cd tools && python3 -m nonos_test262 compare LINUX_LOG NONOS_LOG`.
# Each file is held to its sha256; test262 is fetched by git at the pinned
# commit and held to the tree digest of tools/nonos_test262. TEST262_DRIVE=0
# builds the runner alone, without the suite: the form the image build
# takes, with QJS_DIR filled beforehand (tools/nix/capsules.nix, test262).
# The runner carries the suite of QuickJS-ng as well, `run-test262 qjs`
# (qjs_suite.c, laid out by qjs-suite.sh into OUT/qjs-suite).
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$(mkdir -p "${1:?OUT}" && cd "$1" && pwd)"
ARCH="${2:-x86_64}"
CC="${CC:-$ROOT/target/nonos_musl$([ "$ARCH" = x86_64 ] || echo "-$ARCH")/nonos-cc}"
# Made absolute: the compile runs from the source directory, and make names
# the compiler from the root of the tree.
case "$CC" in /*) ;; */*) CC="$PWD/$CC" ;; esac
V=0.15.1
REL="https://github.com/quickjs-ng/quickjs/releases/download/v$V"
TAG="https://raw.githubusercontent.com/quickjs-ng/quickjs/v$V"
FILES=(
	"quickjs-amalgam.zip $REL/quickjs-amalgam.zip d4dbf9cbf7a855c790d3c4c468ac45b00371d56fd8ae26e1aaa1d336efc589d8"
	"run-test262.c $TAG/run-test262.c 6e9678dbf1ffcd0ca3d3561e7b950259d9273e9e833747e5ae56d35fb61ded26"
	"test262.conf $TAG/test262.conf 20bb96542cf064b0eb01039f2a178c6d58b0b713f2b012585195c777b8e8b2d9"
	"cutils.h $TAG/cutils.h b93331edd1bf86e1c0b516657d0b16b95bba5f24d799d9824df16f903173b5c2"
	"list.h $TAG/list.h cb6e24e8ee54bccdd66234fe54cd702d1160b9841db2b9b9adeb5003afe301d5"
	"quickjs-c-atomics.h $TAG/quickjs-c-atomics.h 29883c742a5c512278fce54d19b1b9af949006e1d7dfc9ffa2e0946b184d8c5c"
)
# The test262 commit the submodule names of the v0.15.1, and the tree it holds.
T262_COMMIT=d5e73fc8d2c663554fb72e2380a8c2bc1a318a33
T262_DIGEST=fa4bf39e21325e8aab83f06b764b9ca73ec5fbe0868ffe2b1dd869644fdde33a

DL="${QJS_DIR:-$OUT/dl}"
mkdir -p "$DL"
for f in "${FILES[@]}"; do
	read -r name url sum <<< "$f"
	[ -f "$DL/$name" ] || { curl -fsSL --retry 5 --retry-delay 10 -o "$DL/$name.part" "$url"; mv "$DL/$name.part" "$DL/$name"; }
	echo "$sum  $DL/$name" | sha256sum -c --quiet -
done
SRC="$OUT/src"
rm -rf "$SRC"; mkdir -p "$SRC" "$OUT/bin"
unzip -q -o "$DL/quickjs-amalgam.zip" -d "$SRC"
cp "$DL/run-test262.c" "$DL/cutils.h" "$DL/list.h" "$DL/quickjs-c-atomics.h" "$SRC/"
# What the runner needs changed, each patch saying why; each applies on
# Linux as on NONOS, so the two runs are of the same runner.
for p in "$HERE"/patches/*.patch; do
	patch -d "$SRC" -p1 --forward --quiet < "$p"
done
rm -f "$OUT/bin/run-test262"
# The suite of QuickJS-ng rides inside the runner (qjs_suite.c), whose
# main hands every other command line to that of run-test262.
bash "$HERE/qjs-suite.sh" "$DL" "$OUT/qjs-suite"
(cd "$ROOT/tools" && python3 -m nonos_test262.embed "$OUT/qjs-suite") > "$SRC/qjs_suite_data.c"
cp "$HERE/qjs_suite.c" "$HERE/qjs_suite.h" "$SRC/"
(cd "$SRC" && $CC -O2 -Wall -Wextra -Werror -c qjs_suite.c && $CC -O2 -c qjs_suite_data.c &&
	$CC -O2 -D_GNU_SOURCE -DQJS_BUILD_LIBC -Dmain=run262_main -I. -o "$SRC/run-test262" \
	run-test262.c quickjs-amalgam.c qjs_suite.o qjs_suite_data.o -lm -lpthread)
# Native or not built: the runner reaches OUT/bin only past the check.
case "$CC" in */nonos-cc)
	bash "$ROOT/tools/nonos-native-check" program "$ARCH" "$SRC/run-test262" "$(dirname "$CC")" ;;
esac
mv "$SRC/run-test262" "$OUT/bin/run-test262"

[ "${TEST262_DRIVE:-1}" = 0 ] && exit 0
T262="$DL/test262"
if [ "$(git -C "$T262" rev-parse HEAD 2>/dev/null || true)" != "$T262_COMMIT" ]; then
	rm -rf "$T262"; mkdir -p "$T262"
	git -C "$T262" init -q
	git -C "$T262" fetch -q --depth 1 https://github.com/tc39/test262 "$T262_COMMIT"
	git -C "$T262" checkout -q FETCH_HEAD
fi
got="$(cd "$ROOT/tools" && python3 -m nonos_test262 digest "$T262")"
[ "$got" = "$T262_DIGEST" ] || { echo "build.sh: test262 tree digest $got, not the pinned $T262_DIGEST" >&2; exit 1; }

DRIVE="$OUT/drive"
rm -rf "$DRIVE"; mkdir -p "$DRIVE/test262"
cp -R "$T262/harness" "$T262/test" "$DRIVE/test262/"
grep -v '^errorfile=' "$DL/test262.conf" > "$DRIVE/test262.conf"
echo "test262: $OUT/bin/run-test262 and $DRIVE ($(find "$DRIVE/test262/test" -type f | wc -l) files)"
