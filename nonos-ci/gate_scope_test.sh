#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The scope rule of the "extracted modules current" step, nonos-ci/gate_scope.sh,
# on a made repository: a unit of prose, pictures or baselines skips the walk;
# Rust anywhere, the extraction tree, the pinned toolchain and any file no rule
# names run it; NONOS_GATE_FULL=1, which land.sh sets, runs it for every unit.
set -euo pipefail
unset NONOS_GATE_FULL
. "$(cd "$(dirname "$0")" && pwd)/gate_scope.sh"
d="$(mktemp -d)"; trap 'rm -rf "$d"' EXIT
cd "$d"; git init -q -b main; git config user.name t; git config user.email t@t
mkdir -p src/a docs verification/extraction
echo a > src/a/x.rs; echo d > docs/p.md; echo m > verification/extraction/m.json
git add -A; git commit -qm base
n=0
check() { # NAME WANT(skip|run) FULL(0|1) FILE TEXT
    git checkout -q -B "t-$1" main; mkdir -p "$(dirname "$4")"; echo "$5" > "$4"; git add -A; git commit -qm "$1"
    if NONOS_GATE_FULL="$3" extraction_inert main; then got=skip; else got=run; fi
    [ "$got" = "$2" ] || { echo "gate-scope: $1: got $got, want $2"; exit 1; }
    n=$((n + 1))
}
check page skip 0 docs/p.md changed
check notes skip 0 notes.txt new
check baseline skip 0 scripts/baselines/unreachable.txt row
check picture skip 0 docs/shot.png new
check kernel-rs run 0 src/a/x.rs changed
check userland-rs run 0 userland/c/src/lib.rs new
check other-rs run 0 nonos-bootloader/src/main.rs new
check manifest run 0 verification/extraction/m.json changed
check extraction-page run 0 verification/extraction/notes.md new
check toolchain run 0 tools/nix/proof-tools.nix new
check unmapped run 0 abi/receipt_chain.toml new
check unmapped-script run 0 scripts/sweep.sh new
check full-page run 1 docs/p.md again
echo "gate-scope: the extracted step skips only units that are all prose, pictures or baselines ($n cases)"
