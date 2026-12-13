#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The sdk tree of tools/nix/dart-sources.json for a build outside Nix:
#   bash userland/nonos_dart/tree.sh DIR
# Each pin is fetched at its commit into its path under DIR/sdk (a shallow
# fetch of that commit alone, held to it by git rev-parse), and only the
# parts the build of the runtime reads are checked out (the sparse patterns
# below): a whole checkout of the sdk and of ICU, Perfetto and BoringSSL is
# several times the size. The Nix build (tools/nix/dart-runtime.nix) takes
# each tree whole, held to its Nix hash. The sdk keeps its .git, from which
# tools/make_version.py reads the time of the commit.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
[ $# = 1 ] || { echo "usage: tree.sh DIR" >&2; exit 2; }
mkdir -p "$1"
SDK="$(cd "$1" && pwd)/sdk"
[ ! -e "$SDK" ] || { echo "nonos_dart tree: $SDK is there already" >&2; exit 1; }
# PATH under the sdk, then its sparse patterns.
SPARSE='.	/.gn /BUILD.gn /DEPS /build/ /runtime/ /tools/ /utils/ /sdk/ /sdk_args.gni /samples/embedder/ /third_party/double-conversion/ /third_party/boringssl/ /third_party/perfetto/ /third_party/cpu_features/
third_party/zlib	/*
third_party/libcxx	/include/ /src/ /vendor/ /utils/
third_party/libcxxabi	/include/ /src/
third_party/libc	/shared/ /src/__support/ /hdr/ /include/
third_party/boringssl/src	/* !/fuzz/ !/third_party/ /third_party/fiat/
third_party/perfetto/src	/include/ /src/protozero/ /src/base/ /protos/ /BUILD.gn /gn/ /build_overrides/
third_party/icu	/BUILD.gn /*.gni /source/common/ /source/i18n/ /source/stubdata/ /flutter/'
python3 -c 'import json, sys
for commit, p in json.load(open(sys.argv[1]))["sources"].items():
    print(p["path"], p["url"], commit)' "$ROOT/tools/nix/dart-sources.json" | sort |
while read -r path url commit; do
	patterns="$(printf '%s\n' "$SPARSE" | awk -F'\t' -v p="$path" '$1 == p { print $2 }')"
	[ -n "$patterns" ] || { echo "nonos_dart tree: no sparse patterns for $path" >&2; exit 1; }
	dir="$SDK/$path"
	mkdir -p "$dir"
	git -C "$dir" init -q
	git -C "$dir" fetch -q --depth 1 --filter=blob:none "$url" "$commit"
	read -ra pats <<< "$patterns"
	git -C "$dir" sparse-checkout set --no-cone "${pats[@]}"
	git -C "$dir" -c advice.detachedHead=false checkout -q FETCH_HEAD
	got="$(git -C "$dir" rev-parse HEAD)"
	[ "$got" = "$commit" ] || { echo "nonos_dart tree: $path is $got, not $commit" >&2; exit 1; }
	echo "nonos_dart tree: $path $commit"
done
