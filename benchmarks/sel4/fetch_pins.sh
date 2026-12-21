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
# Fetches the formally verified microkernel CMP-KRN compares against: the
# seL4 benchmark suite as release 17.0.0 of sel4bench-manifest names it,
# the newest release on 2026-12-21. The manifest is pinned by commit, and
# it pins every project it lists, the kernel included, by commit; each is
# fetched at that commit and refused if it is anything else. It fetches
# once into the directory given and checks again on every call.
set -eu

dir=${1:?usage: fetch_pins.sh <dir>}
mkdir -p "$dir"
cd "$dir"

manifest=fbc023a8e8db92fa77f486d7bde6323207a98115

at() {
    # at <url> <path> <commit>: <path> holds <url> at <commit>, or the run
    # stops. Its git data sits apart, under .gitdirs, and <path>/.git is a
    # pointer file, as the repo tool leaves it: the musllibc build copies a
    # project and removes its .git with rm -f, which a directory refuses.
    if [ ! -e "$2/.git" ]; then
        mkdir -p "$PWD/.gitdirs/$(dirname "$2")"
        git init -q --separate-git-dir "$PWD/.gitdirs/$2" "$2"
        git -C "$2" fetch -q --depth 1 "$1" "$3"
        git -C "$2" checkout -q --detach FETCH_HEAD
    fi
    got=$(git -C "$2" rev-parse HEAD)
    [ "$got" = "$3" ] || { echo "fetch_pins: $2 at $got, pinned $3" >&2; exit 1; }
}

at https://github.com/seL4/sel4bench-manifest manifest "$manifest"
# Each project line of the manifest, as url, path and commit; a project
# whose revision is not a full commit id is refused.
python3 -I - manifest/default.xml > projects.txt <<'PY'
import re, sys, xml.etree.ElementTree as ET
root = ET.parse(sys.argv[1]).getroot()
base = {"seL4": "https://github.com/seL4", "nanopb": "https://github.com/nanopb",
        "opensbi": "https://github.com/riscv", "seL4_projects": "https://github.com/SEL4PROJ"}
for p in root.findall("project"):
    name, rev = p.get("name"), p.get("revision", "")
    if not re.fullmatch(r"[0-9a-f]{40}", rev):
        sys.exit(f"fetch_pins: {name} is not pinned by commit")
    path = p.get("path", name.removesuffix(".git"))
    links = ";".join(f"{l.get('src')}>{l.get('dest')}" for l in p.findall("linkfile"))
    print(f"{base[p.get('remote', 'seL4')]}/{name} {path} {rev} {links}")
PY
while read -r url path rev links; do
    at "$url" "$path" "$rev"
    for l in $(echo "$links" | tr ';' ' '); do ln -sf "$path/${l%%>*}" "${l##*>}"; done
done < projects.txt
echo "fetch_pins: sel4bench-manifest $manifest and its $(wc -l < projects.txt) projects match their pins"
