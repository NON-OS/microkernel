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
# along with this program. If not, see <https://www.gnu.org/licenses/>.
#
# go_std.sh DEST: lays in DEST the Go build cache of the standard library
# a Go test of the agent links (the packages `go list -deps -test` names
# for a test of a file, and maps, math/big, container/heap and
# container/list besides), built by the go on the path with the settings
# of the box (script.rs GO_BEFORE): no cgo, no vet, one job at a time.
# Run by the go of the go image at its build, DEST is /usr/lib/go/nonos-std
# in the image (script.rs GO_STD); the cache names the go that built it, so
# it serves that go alone. Measured on the host: 61 MB, 9.4 s, 286 MiB.
set -eu
DEST=$1
W=$(mktemp -d)
trap 'rm -rf "$W"' EXIT
mkdir -p "$DEST"
printf 'module agent\n\ngo 1.21\n' > "$W/go.mod"
printf 'package agent\n' > "$W/a.go"
printf 'package agent\n\nimport "testing"\n\nfunc TestA(t *testing.T) {}\n' > "$W/a_test.go"
cd "$W"
export GOCACHE="$DEST" GOFLAGS='-vet=off -p=1' CGO_ENABLED=0 GOTOOLCHAIN=local GOENV=off \
    GOTELEMETRY=off GOPROXY=off HOME="$W" GOPATH="$W/go"
go build $(go list -deps -test . | grep -v '^agent') maps math/big container/heap container/list
