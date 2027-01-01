# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Which slow gate steps a unit may skip, sourced by local-checks.sh and by
# gate_scope_test.sh. The rule fails closed: a step is skipped only when every
# file the unit changes is known not to feed it, so a file no rule names runs
# the step. NONOS_GATE_FULL=1 runs every step whatever the unit touches;
# land.sh sets it, so the commit that lands, the one the image is built
# from, always passes the whole set.

gate_full() {
    [ "${NONOS_GATE_FULL:-0}" = 1 ]
}

# Whether no file of the unit BASE..HEAD can make an extracted module stale:
# only prose, pictures and the ratchet baselines outside the extraction tree.
extraction_inert() { # BASE
    local f
    gate_full && return 1
    while IFS= read -r f; do
        case "$f" in
            verification/extraction/* | tools/extraction/* | tools/nix/proof-tools.nix) return 1 ;;
            *.md | *.txt | *.png | *.svg | *.jpg) ;;
            *) return 1 ;;
        esac
    done < <(git diff --name-only --no-renames "$1..HEAD")
    return 0
}

# Whether no file of the unit BASE..HEAD is one the kernel is made from: only
# pages and pictures outside src, the checks themselves and crates that no
# kernel links. Any other file, one no rule names too, has it checked.
kernel_inert() { # BASE
    local f
    gate_full && return 1
    while IFS= read -r f; do
        case "$f" in
            src/* | nonos-ci/kernel-check.sh) return 1 ;;
            docs/* | adr/* | nonos-ci/* | nonos-apple-stage1/* | userland/*_proofs/*) ;;
            *.md | *.png | *.svg | *.jpg) ;;
            *) return 1 ;;
        esac
    done < <(git diff --name-only --no-renames "$1..HEAD")
    return 0
}
