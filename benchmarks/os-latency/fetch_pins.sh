#!/bin/sh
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

# Fetches the comparison kernels the method pins and refuses any byte that
# differs from the pin, so a run on Linux or seL4 is always the code the
# published table names. It fetches once into the directory given and checks
# again on every later call, so a run can work offline after the first.
set -eu

dir=${1:?usage: fetch_pins.sh <dir>}
mkdir -p "$dir"
cd "$dir"

linux=linux-6.12.123.tar.xz
linux_sha=392e4f76ff9c70efabf4dc6d35ed340934b8b8c58e1c02fe8e19c53d842d37d5
manifest=f62d3758981a0ce77887b5821458472de4f20984

[ -f "$linux" ] || curl -fsSL -o "$linux" "https://cdn.kernel.org/pub/linux/kernel/v6.x/$linux"
echo "$linux_sha  $linux" | sha256sum -c -

# The manifest pins every sel4bench project, the kernel included, by commit.
if [ ! -d sel4bench-manifest ]; then
    git init -q sel4bench-manifest
    git -C sel4bench-manifest fetch -q --depth 1 https://github.com/seL4/sel4bench-manifest "$manifest"
    git -C sel4bench-manifest checkout -q --detach FETCH_HEAD
fi
got=$(git -C sel4bench-manifest rev-parse HEAD)
[ "$got" = "$manifest" ] || { echo "fetch_pins: manifest at $got, pinned $manifest" >&2; exit 1; }
if grep -E '<project ' sel4bench-manifest/default.xml | grep -vqE 'revision="[0-9a-f]{40}"'; then
    echo "fetch_pins: a manifest project is not pinned by commit" >&2
    exit 1
fi
echo "fetch_pins: $linux and sel4bench-manifest $manifest match their pins"
