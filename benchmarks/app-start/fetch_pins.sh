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
# Fetches GNOME OS, the desktop CMP-APP times its applications on, and
# refuses any byte that differs from its pin: release 51.2, the stable one
# on 2026-12-21, as the install image GNOME publishes. GNOME publishes no
# sum beside it, so the pin is the sha256 of the file as fetched that day.
# It fetches once into the directory given and checks again on every call.
set -eu

dir=${1:?usage: fetch_pins.sh <dir>}
mkdir -p "$dir"
cd "$dir"

iso=gnome_os_51.2-x86_64.iso
iso_sha=7aeda7c22358f63c4c062e0e8694665b86d394e350403a2f70d6cf24c01b3e54

# os.gnome.org/download/stable/51 redirects here, the mirror of tag 51.2.
[ -f "$iso" ] || curl -fsSL -o "$iso" "https://1270333429.rsc.cdn77.org/tag/51.2/$iso"
echo "$iso_sha  $iso" | sha256sum -c -
echo "fetch_pins: $iso matches its pin"
