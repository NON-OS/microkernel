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
# terminal against, from its upstream archive, and refuses any byte that
# differs from its pin: release 20251205, the newest on 2026-12-20. It
# fetches once into the directory given and checks again on every call.
set -eu

dir=${1:?usage: fetch_pins.sh <dir>}
mkdir -p "$dir"
cd "$dir"

vttest=vttest-20251205.tgz
vttest_sha=cd6886f9aefe6a3f6c566fa61271a55710901a71849c630bf5376aa984bf77cc

[ -f "$vttest" ] || curl -fsSL -o "$vttest" "https://invisible-island.net/archives/vttest/$vttest"
echo "$vttest_sha  $vttest" | sha256sum -c -

# Unpacked only after the archive passed its check above.
[ -d vttest-20251205 ] || tar xzf "$vttest"
echo "fetch_pins: $vttest matches its pin"
