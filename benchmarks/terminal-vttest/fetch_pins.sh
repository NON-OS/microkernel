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
# Fetches vttest, the VT100 to VT520 conformance program CMP-TRM runs the
# terminal against, and xterm, the terminal vttest was written against and
# the reference its screens are compared with, each from its upstream
# archive, and refuses any byte that differs from its pin: vttest 20251205
# and xterm 414, the newest of each on 2026-12-21. It fetches once into
# the directory given and checks again on every call.
set -eu

dir=${1:?usage: fetch_pins.sh <dir>}
mkdir -p "$dir"
cd "$dir"

vttest=vttest-20251205.tgz
vttest_sha=cd6886f9aefe6a3f6c566fa61271a55710901a71849c630bf5376aa984bf77cc

xterm=xterm-414.tgz
xterm_sha=1c51b31fa05e07cc4d9f18d72b1ceb5cb7bebb6575118f99e6fe2539467ad2b4

[ -f "$vttest" ] || curl -fsSL -o "$vttest" "https://invisible-island.net/archives/vttest/$vttest"
echo "$vttest_sha  $vttest" | sha256sum -c -
[ -f "$xterm" ] || curl -fsSL -o "$xterm" "https://invisible-island.net/archives/xterm/$xterm"
echo "$xterm_sha  $xterm" | sha256sum -c -

# Unpacked only after the archives passed their checks above.
[ -d vttest-20251205 ] || tar xzf "$vttest"
[ -d xterm-414 ] || tar xzf "$xterm"
echo "fetch_pins: $vttest and $xterm match their pins"
