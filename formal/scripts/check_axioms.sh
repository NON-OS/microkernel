#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Prints the axiom closure of every headline theorem and fails when one rests
# on sorryAx or on any axiom beyond propext, Classical.choice and Quot.sound,
# or when the formal/ sources contain sorry, admit or an axiom declaration.
# Run from formal/ after `lake build`. Writes the profile to $1 when given.
set -euo pipefail

out="${1:-/dev/stdout}"
base="$(lake env lean Axioms.lean)"
admission="$(lake env lean AxiomsAdmission.lean)"
profile="$(printf '%s\n%s\n' "$base" "$admission")"
printf '%s\n' "$profile" > "$out"

expected=419
lines=$(printf '%s\n' "$profile" | grep -c "depends on axioms\|does not depend on any axioms" || true)
if [ "$lines" -ne "$expected" ]; then
  echo "check_axioms: expected $expected axiom lines, got $lines" >&2
  printf '%s\n' "$profile" >&2
  exit 1
fi

bad=$(printf '%s\n' "$profile" | grep -o "\[[^]]*\]" | tr -d '[]' | tr ',' '\n' | sed 's/^ *//' \
  | grep -v -x -e propext -e Classical.choice -e Quot.sound -e '' || true)
if [ -n "$bad" ]; then
  echo "check_axioms: unexpected axioms: $bad" >&2
  exit 1
fi

hits=$(grep -rnwE 'sorry|admit' --include='*.lean' Formal Formal.lean Axioms.lean AxiomsAdmission.lean || true)
axioms=$(grep -rnE '^\s*axiom\s' --include='*.lean' Formal Formal.lean Axioms.lean AxiomsAdmission.lean || true)
if [ -n "$hits$axioms" ]; then
  echo "check_axioms: escape hatch in formal/ sources:" >&2
  printf '%s\n%s\n' "$hits" "$axioms" >&2
  exit 1
fi
# The per-theorem assumption table (F-12) is current for this profile.
python3 "$(dirname "$0")/assumptions.py" <(printf '%s\n' "$profile") --check
python3 "$(dirname "$0")/test_assumptions.py" <(printf '%s\n' "$profile")
# The same table for verification/lean, over the theorems AxiomProfile.lean
# names (the flagship set its corpus root hashes).
vl="$(dirname "$0")/../../verification/lean"
(cd "$vl" && lake build >&2)
vl_profile="$(cd "$vl" && lake env lean AxiomProfile.lean)"
python3 "$(dirname "$0")/assumptions.py" <(printf '%s\n' "$vl_profile") --check \
  --tree "$vl" --src Nonos --axioms "$vl/AxiomProfile.lean"
# No theorem sits outside both tables (F-12).
python3 "$(dirname "$0")/assumption_cover.py" --self-test
python3 "$(dirname "$0")/assumption_cover.py" "$(dirname "$0")/.." Formal
python3 "$(dirname "$0")/assumption_cover.py" "$vl" Nonos
# The extraction tier: its table lists exactly the theorems its sources
# print (cheap, no build; regenerate from a build log with
# assumptions_extraction.py LOG).
python3 "$(dirname "$0")/assumptions_extraction.py" --names
echo "check_axioms: ok" >&2
