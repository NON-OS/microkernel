#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The engineering checks a change passes before review, in one run: no
# todo!, unimplemented!, sorry or admit added, tools/nonos-unit-check
# (rustfmt, no #[allow] added, no key material, inputs.json
# current), no lint switch added beyond the baseline, a SAFETY reason on
# every unsafe block in a touched Rust file, Cargo.lock path dependencies,
# every lock naming the STARKs commit flake.lock pins, the host signer kept
# on the host, the documentation standard on every changed page, the demo
# screens built when the change touches an app or libc, every proof crate
# the change reaches built and tested, every capsule it reaches checked
# for its own target, the kernel for both of its own, the extraction
# families current, and
# every fuzz target of the tree named in fuzz/targets.json, no admission of
# unsupported work beyond the baseline, every crate's tests in a lane, no
# kernel pub fn left without a caller, the README figures matching the
# evidence, and the ring 0 source the change adds per module, reported. It
# changes nothing.
#
#   nonos-ci/local-checks.sh [base]   (default: origin/main)
set -uo pipefail

base="${1:-origin/main}"
fail=0
# shellcheck source=nonos-ci/gate_scope.sh
. "$(dirname "$0")/gate_scope.sh"
# Every step runs as a job of its own, side by side (nonos-ci/gate_steps.sh).
# shellcheck source=nonos-ci/gate_steps.sh
. "$(dirname "$0")/gate_steps.sh"
stubs() {
    ! git diff "$base..HEAD" | grep -E '^\+.*(todo!\(|unimplemented!\(|\bby sorry\b)|^\+\s*sorry\b|^\+\s*admit\s*$'
}
# Every shell script of the build, the checks and the tools is read by bash
# without being run: a line kept twice by a merge stops here, not at the
# release workflow. The first line of each names the shell; the sealed tests
# of benchmarks are bodies another script wraps.
scripts_parse() {
    local file bad=0
    while IFS= read -r file; do
        case "$(head -n 1 "$file")" in
            *zsh*|*fish*) continue ;;
        esac
        bash -n "$file" || bad=1
    done < <(git ls-files '*.sh' ':!benchmarks' ':!third_party' ':!userland/upstream-src')
    return "$bad"
}
# The demo screens mount the apps over a stand-in for libc
# (userland/demo_screen_proofs/libc_shim): a libc call an app gains that the
# stand-in lacks fails here, not on main. Built only when the unit touches
# what they mount.
screens() {
    git diff --quiet "$base..HEAD" -- userland/libc userland/app_skeleton userland/toolkit \
        'userland/capsule_*' userland/demo_screen_proofs && return 0
    (cd userland/demo_screen_proofs && cargo test --quiet --no-run --locked)
}

# Every unsafe block in a Rust file the unit touches says why it holds, test
# crates included (tools/ratchets/safety_comments.py). The ratchet reads the
# tree; only the touched files' lines fail here, so another unit debt
# never blocks this one and this its never lands.
safety() {
    local touched out
    touched="$(git diff --no-renames --name-only --diff-filter=AM "$base..HEAD" -- '*.rs')"
    [ -n "$touched" ] || return 0
    out="$(python3 tools/ratchets/safety_comments.py 2>&1)"
    ! grep -F -f <(sed 's/^/::error::/; s/$/:/' <<< "$touched") <<< "$out"
}

# Every test lane the unit reaches, each proof crate and each crate of
# tools/nix/test-lanes.json with its arguments, found by what each mounts
# (tools/nonos_proofs_affected), built and tested; the nightly run takes
# every one (.github/workflows/ci-proofs-all.yml).
proofs() {
    python3 -m tools.nonos_proofs_affected --base "$base"
}

# STARKs is pinned once, in flake.lock; every manifest and Cargo.lock must name that
# commit, or nix fails every profile at stale-starks. A unit that moves
# flake.lock or the sync tool must leave the whole tree in step; one that
# touches a lock fails on that lock alone, so a stale main never blocks a
# unit that did not make it stale.
starks() {
    local touched out
    touched="$(git diff --no-renames --name-only "$base..HEAD" -- '*Cargo.lock' '*Cargo.toml' flake.lock tools/nonos-starks-sync tools/nonos_starks)"
    [ -n "$touched" ] || return 0
    out="$(python3 tools/nonos-starks-sync --check 2>&1)" && return 0
    if grep -qxE 'flake.lock|tools/nonos-starks-sync|tools/nonos_starks/.*' <<< "$touched"; then
        echo "$out"
        return 1
    fi
    ! grep -F -f <(sed 's/$/:/' <<< "$touched") <<< "$out"
}

# A unit that moves the STARKs pin lands only after the new commit faces its
# red team (tools/starks-redteam): any forgery accepted fails the push.
redteam() {
    local was now
    was="$(git show "$base:flake.lock" | jq -r .nodes.starks.locked.rev)"
    now="$(jq -r .nodes.starks.locked.rev flake.lock)"
    [ "$was" = "$now" ] || python3 tools/starks-redteam
}

# The READMEs of the generated extraction families list which refinement
# module proves which crate; one stale against the manifests and proofs
# fails here, and `python3 tools/extraction/family_readme.py` rewrites it.
families() {
    git diff --quiet "$base..HEAD" -- verification/extraction tools/extraction && return 0
    python3 tools/extraction/family_readme.py --check
}

# A kernel source change that alters extracted code lands with its
# regeneration: the extracted modules it reaches are rebuilt and compared.
# The versions tools/nix/proof-tools.nix pins come from the nix store when not
# on PATH; without them a unit that reaches an extracted module fails.
extracted() {
    local t v d
    # A unit of prose, pictures and baselines alone cannot make an extracted
    # module stale, so the slow walk is skipped (nonos-ci/gate_scope.sh).
    extraction_inert "$base" && return 0
    for t in charon aeneas; do
        command -v "$t" > /dev/null && continue
        v="$(grep -A1 "pname = \"$t\"" tools/nix/proof-tools.nix | sed -n 's/.*version = "\(.*\)";/\1/p')"
        for d in /nix/store/*-"$t-$v"/bin; do [ -x "$d/$t" ] && PATH="$d:$PATH"; done
    done
    python3 tools/extraction/check_changed.py "$base"
}

step "no stubs" stubs
step "shell scripts parse" scripts_parse
step "unit check" python3 tools/nonos-unit-check --base "$base"
step "safety comments" safety
step "lint switches" python3 scripts/check_allows.py --since "$base"
step "path locks" python3 scripts/check_path_locks.py
step "STARKs pin" starks
step "STARKs red team" redteam
step "host signer stays on the host" python3 scripts/check_sign_host_only.py
step "documentation" bash nonos-ci/check-docs.sh "$(git merge-base "$base" HEAD)"
step "demo screens build" screens
step "proof crates" proofs
# The shrink-only counts of the static checks, a grep each
# (nonos-ci/count-baselines.sh).
step "shrink-only counts" bash nonos-ci/count-baselines.sh
# The strict lint of the flake check, on the crates the unit changes, for
# the host and aarch64.
step "strict lint of changed crates" python3 nonos-ci/lint_changed.py --base "$base"
# Each flake derivation of a path list sees what its recipe runs, with no
# Nix build.
step "path lists hold what recipes reach" python3 nonos-ci/src_closure.py
# Each capsule build, in make and the flake, is given the variables its
# build scripts refuse to build without.
step "capsule builds given what build scripts need" python3 nonos-ci/build_env.py
# The proof crates test a capsule's pure files on the host, never its
# binary: each capsule the unit reaches, through its tree, a path dependency
# or a file it embeds, is checked by cargo for x86_64-nonos-user too, so one
# that no longer compiles for its target is refused here, not on main
# (tools/nonos_capsule_check). One that needs an input only the image build
# makes is named as unchecked, not passed.
step "capsules build for their target" python3 -m tools.nonos_capsule_check --base "$base"
# The kernel itself, which no proof crate compiles, for both machines it
# ships on.
step "kernel compiles" bash nonos-ci/kernel-check.sh "$base"
step "extraction family readmes" families
step "extracted modules current" extracted
# The nightly fuzz workflow plans from fuzz/targets.json and stops when a
# fuzz/Cargo.toml has a target the list does not name; the same check here
# fails the change that adds the target, not the night after it.
step "fuzz target list" python3 nonos-ci/fuzz_targets.py --check
# A source pinned in tools/nix/sources.txt, or a tool or flake input in
# toolchain.txt, names its licence; one added without fails here.
step "source licence columns" sh -c 'cd tools && python3 -m nonos_sbom.source_licences --columns'
# Every copyleft part of beside.json reaches a recipe that pins it, and every
# source those recipes fetch is pinned, so make copyleft-sources gathers the
# whole set; this reads the tree alone and fetches nothing.
step "copyleft source set" sh -c 'cd tools && python3 -m nonos_sbom.copyleft_sources --plan >/dev/null'
# Checks of the static run that landings broke when only the release run
# had them: a new admission of unsupported work, a test crate no lane runs,
# a kernel pub fn whose last caller a change removed, and a README figure
# the evidence no longer gives. Each takes seconds, so the change that
# breaks one is refused instead of the release candidate.
step "stub admissions" python3 scripts/check_stubs.py
step "test lanes" python3 scripts/check_test_lanes.py
# A suite breaks when a walk of booted rows or a file it reads changes, and
# the static run sees it only on main: each suite whose folder names a walk
# this unit changes or globs for walks, and each suite of tools/ and nonos-ci/
# whose folder, named paths or imported packages this unit changes, runs here,
# and so does each check script of the static run whose script, arguments or
# the scripts and tools it runs this unit changes (check_tool_suites --changed).
step "suites that read a changed file" python3 scripts/check_tool_suites.py --changed "$base"
step "unreachable kernel functions" python3 scripts/check_unreachable.py
step "README figures" python3 nonos-ci/readme_figures_check.py
step "release row count" python3 tools/nonos-gate-count --check
# The scripts of the flake check static-abi, each run and not only up to the
# first that fails.
step "ABI and contract checks" python3 nonos-ci/flake_scripts.py static-abi
steps_finish

# Each line this change adds that writes a possessive or a contraction with an
# apostrophe and s (nonos-ci/check-apostrophe-s.py, upstream text left out);
# reported. tools/doc_cite/apos.py rewrites the forms that have a safe rewrite.
python3 nonos-ci/check-apostrophe-s.py check "$base" 2>&1 | sed 's/^/local-checks: note apostrophe s: /'

# Where documentation, module size and page wording (tools/doc_style) fall short, tree-wide; reported.
for t in doc_audit doc_style; do python3 "tools/$t/$t.py" --summary 2>/dev/null | sed 's/^/local-checks: note /'; done

# Ring 0 source this change adds or removes, per module (tools/nonos_tcb
# delta, from git alone); reported, and a failure only once it gains --block.
python3 -m tools.nonos_tcb delta --base "$base" 2>/dev/null | sed 's/^/local-checks: note /'
if [ "$fail" -ne 0 ]; then
    echo "local-checks: FAIL"
    exit 1
fi
echo "local-checks: pass ($(git rev-list --count "$base..HEAD") commits)"
