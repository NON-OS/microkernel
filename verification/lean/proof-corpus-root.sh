#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# The proof-corpus root: a reproducible 32-byte commitment over the machine
# checked Lean corpus. It is what binds "these properties were proven" to the
# attested kernel image. The root is a hash over, in canonical order:
#
#   - every Nonos Lean source (path + sha256), so a changed proof changes the
#     root;
#   - the pinned lean-toolchain, so the checker version is part of the claim;
#   - the axiom summary emitted by AxiomProfile, so the root only forms when
#     every theorem AxiomProfile names depends on Lean's standard axioms
#     alone, and no source in the corpus declares an axiom or writes sorry.
#     AxiomCensus.lean then holds every theorem in the built environment to
#     the same three axioms; the census gates the root and is not hashed
#     into it;
#   - every source file under verification/extraction and formal/ (path +
#     sha256), build output aside. The level-1 bindings rest on the extraction
#     tier (REFINEMENT.md): its crates mount the kernel source, its Lean is
#     what Charon and Aeneas produce from them, and its refinement theorems
#     import formal/, the whole-system model. A change there changes the
#     root. This script hashes those trees; it does not build them. The
#     extraction's own gate is the verify workflow (regen.py for drift, lake
#     build, stated_axioms.py), which needs Mathlib and the Aeneas library.
#
# The build must pass and the axiom profile must be clean (no sorryAx, no axiom
# outside the standard three) or this script exits non-zero and prints nothing.
# Run from verification/lean. Feed the printed root to nonos-stark-enroll as the
# kernel attestation's verification public input.

set -euo pipefail
cd "$(dirname "$0")"

case "$(uname -s)" in
  Darwin) SHA256="shasum -a 256" ;;
  *)      SHA256="sha256sum" ;;
esac
sha() { $SHA256 "$1" | cut -d' ' -f1; }
sha_stdin() { $SHA256 | cut -d' ' -f1; }

# 1. The proofs must actually check.
lake build >/dev/null 2>&1 || { echo "proof-corpus-root: lake build failed" >&2; exit 1; }

# 2. The axiom profile must be clean: every theorem it names has exactly one
# record, and every axiom in each record's bracketed list is one of the
# standard three (check_axiom_profile.py). Lean quotes theorem names and not
# axioms, so reading quoted names alone passed any axiom (NKA-2026-014).
if ! axioms="$(lake env lean AxiomProfile.lean 2>&1)"; then
  echo "proof-corpus-root: AxiomProfile did not check" >&2
  printf '%s\n' "$axioms" >&2
  exit 1
fi
if ! printf '%s\n' "$axioms" | python3 check_axiom_profile.py AxiomProfile.lean; then
  echo "proof-corpus-root: axiom profile not clean; refusing to commit" >&2
  exit 1
fi
# The census covers every theorem in the built environment, not only the ones
# the profile names; it is a gate and is not hashed into the root.
declared="$(grep -rhE '^theorem ' Nonos --include='*.lean' | wc -l | tr -d ' ')"
if ! census="$(lake env lean AxiomCensus.lean 2>&1)" \
    || ! printf '%s\n' "$census" | python3 check_axiom_profile.py --census "$declared"; then
  echo "proof-corpus-root: axiom census not clean; refusing to commit" >&2
  exit 1
fi
# The profile covers the theorems it names. An axiom declared, or a sorry
# written, anywhere in the corpus is refused here as well, whatever the
# profile names. (`admit` is not searched for: the corpus defines a function
# of that name, and an `admit` tactic leaves sorryAx, which the closure shows
# for every profiled theorem.)
hatches="$(grep -rEn \
  '\bsorry\b|^[[:space:]]*((private|protected|noncomputable|unsafe|partial)[[:space:]]+)*axiom[[:space:]]' \
  Nonos.lean Nonos --include='*.lean' | grep -v 'no sorry anywhere' || true)"
if [ -n "$hatches" ]; then
  echo "proof-corpus-root: escape hatch in corpus:" >&2
  printf '%s\n' "$hatches" >&2
  exit 1
fi

# 3. Canonical manifest: sorted source hashes, the toolchain, the axiom digest.
manifest="$(mktemp)"
trap 'rm -f "$manifest"' EXIT
{
  echo "toolchain $(cat lean-toolchain)"
  # Deterministic order: sort by path with the C locale so the root is
  # host-independent.
  while IFS= read -r f; do
    printf '%s %s\n' "$f" "$(sha "$f")"
  done < <(find Nonos -name '*.lean' | LC_ALL=C sort)
  # The axiom profile output, hashed, folds the proven-clean fact into the root.
  printf 'axioms %s\n' "$(printf '%s' "$axioms" | sha_stdin)"
  # What the bindings rest on, by path from verification/lean, without build output
  # (.lake, cargo's target, Charon's .llbc, Python caches).
  while IFS= read -r f; do
    printf '%s %s\n' "$f" "$(sha "$f")"
  done < <(find ../extraction ../../formal \( -name .lake -o -name target -o -name __pycache__ \) \
             -prune -o -type f ! -name '*.llbc' -print | LC_ALL=C sort)
} > "$manifest"

root="$(sha "$manifest")"
count="$(grep -rhc '^theorem ' Nonos/*.lean Nonos/Stark/*.lean | awk '{s+=$1} END{print s}')"
modules="$(find Nonos -name '*.lean' | wc -l | tr -d ' ')"
bound="$(grep -c '^\.\./' "$manifest")"

echo "proof-corpus-root: $root"
echo "  modules:  $modules"
echo "  theorems: $count"
echo "  extraction and formal files: $bound"
echo "  toolchain: $(cat lean-toolchain)"
