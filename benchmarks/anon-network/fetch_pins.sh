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
# Fetches the anonymity network clients CMP-NET compares against and
# refuses any byte that differs from its pin, so a run is always the code
# the published table names: C Tor as the Tor Project ships it, and Arti
# as its release crate, which run.py builds with the lockfile it carries,
# and the Nym SOCKS5 client as its release binary. Nym publishes no sum
# beside it, so its pin is the sha256 of the binary fetched on 2026-12-21.
# It fetches once into the directory given and checks again on every later
# call, so a run can work offline after the first.
set -eu

dir=${1:?usage: fetch_pins.sh <dir>}
mkdir -p "$dir"
cd "$dir"

tor=tor-expert-bundle-linux-x86_64-16.0.4.tar.gz
tor_sha=a5ac5838df392c793e98170ff86b4de01d85e9ac11a6471e5c8b6b60c83fc6c7
arti=arti-2.9.0.crate
arti_sha=b82ab0706dc491be86057cea8831ac6ad373654cee6647399a4fa0c58d96fd5a
nym=nym-socks5-client
nym_tag=nym-binaries-v2026.24-kyoto
nym_sha=564222b18ca16450649fa9d5eaa0c9c98652df10baa794ffdf021aea03011fed

[ -f "$tor" ] || curl -fsSL -o "$tor" "https://dist.torproject.org/torbrowser/16.0.4/$tor"
echo "$tor_sha  $tor" | sha256sum -c -
[ -f "$arti" ] || curl -fsSL -o "$arti" "https://static.crates.io/crates/arti/$arti"
echo "$arti_sha  $arti" | sha256sum -c -
[ -f "$nym" ] || curl -fsSL -o "$nym" "https://github.com/nymtech/nym/releases/download/$nym_tag/$nym"
echo "$nym_sha  $nym" | sha256sum -c -

# Unpacked only after the archives passed their checks above.
[ -x tor/tor ] || tar xzf "$tor"
[ -d arti-2.9.0 ] || tar xzf "$arti"
chmod +x "$nym"
echo "fetch_pins: $tor, $arti and $nym match their pins"
