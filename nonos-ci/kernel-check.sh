#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The kernel checked by cargo for aarch64 and for x86_64. The proof crates
# mount its pure files alone, under cfg(test), so a module left out of the
# kernel itself passes every one of them. Checked only: no signing key in
# the environment, nothing linked. A unit that changes nothing the kernel
# is made from skips it (nonos-ci/gate_scope.sh).
#
#   nonos-ci/kernel-check.sh [base]   (default: origin/main)
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
# shellcheck source=nonos-ci/gate_scope.sh
. nonos-ci/gate_scope.sh

kernel_inert "${1:-origin/main}" && { echo "kernel-check: no file of the kernel changed"; exit 0; }

# A directory of its own, so no other step waits for the lock of cargo.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}/kernel-check"
fail=0

check() { # ARCH FEATURES
    local out
    out="$(env -u NONOS_SIGNING_KEY NONOS_USER_TARGET="$1-nonos-user" \
        cargo check --quiet --locked --message-format short --target "$1-nonos.json" \
        -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem \
        --no-default-features --features "$2" 2>&1)" && { echo "kernel-check: $1 ok"; return; }
    echo "kernel-check: the $1 kernel does not compile"
    # The warnings come in hundreds and would push the reason off the end.
    grep -E '(^|: )error' <<< "$out" | head -n 8 || tail -n 8 <<< "$out"
    fail=1
}

check aarch64 microkernel-core,nonos-arch-preview,nonos-smp
check x86_64 microkernel-core,nonos-smp
exit "$fail"
