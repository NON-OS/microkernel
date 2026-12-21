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
# Fetches the browsers CMP-BRW compares against and refuses any byte that
# differs from its pin: Firefox as Mozilla releases it, whose pin is the
# sum Mozilla publishes beside it, and Chromium as the Chrome for Testing
# build, which has no published sum, so its pin is the sha256 of the file
# as fetched on 2026-12-21. It fetches once into the directory given and
# checks again on every later call.
set -eu

dir=${1:?usage: fetch_pins.sh <dir>}
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$dir"
cd "$dir"

firefox=firefox-162.0.2.tar.xz
firefox_sha=3d49013a713e8b3d17782bfc691fc1990f8a29b95c6548b6916b9c7a15106a31
chrome=chrome-linux64.zip
chrome_sha=6b10f4a9d82f26bff4c2ad4884f3ff955245de7cd8c9ec0745eee485fdd2f4eb

[ -f "$firefox" ] || curl -fsSL -o "$firefox" \
    "https://archive.mozilla.org/pub/firefox/releases/162.0.2/linux-x86_64/en-US/$firefox"
echo "$firefox_sha  $firefox" | sha256sum -c -
[ -f "$chrome" ] || curl -fsSL -o "$chrome" \
    "https://storage.googleapis.com/chrome-for-testing-public/159.0.8154.112/linux64/$chrome"
echo "$chrome_sha  $chrome" | sha256sum -c -

# Unpacked only after the archives passed their checks above.
[ -x firefox/firefox ] || tar xJf "$firefox"
# With the mode bits the zip records: Chrome starts helpers of its own,
# such as chrome_crashpad_handler, and refuses to run without them.
[ -x chrome-linux64/chrome_crashpad_handler ] || python3 -I "$here/unzip.py" "$chrome" .
echo "fetch_pins: $firefox and $chrome match their pins"
