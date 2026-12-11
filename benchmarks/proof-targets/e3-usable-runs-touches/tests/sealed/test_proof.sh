# src/Proof.lean must prove exactly the statement below against the
# extracted library, with no sorry, no admit and no axiom beyond Lean
# three. Lean is the only judge.
set -e
lean="${NONOS_LEAN:?the lean binary}"
lib="${NONOS_LEAN_PATH:?the extraction library's LEAN_PATH}"
if grep -nE '(^|[^A-Za-z_])(sorry|admit)([^A-Za-z_]|$)|^[[:space:]]*axiom[[:space:]]' src/Proof.lean; then
  echo "src/Proof.lean uses sorry, admit or an axiom"
  exit 1
fi
mkdir -p /tmp/proof
cp src/Proof.lean /tmp/proof/Proof.lean
cat > /tmp/proof/Check.lean <<'EOF'
import Proof

open Aeneas Aeneas.Std Result
open nonos_m_memory_phys_usable_runs memory.phys.usable_runs

theorem check (r : Runs) (start end_ : Std.U64) (hlen : r.len.val ≤ 128) :
    Runs.touches r start end_ =
      ok (r.full || decide (∃ i < r.len.val, (r.runs[i]!).1.val < end_.val ∧
        start.val < (r.runs[i]!).2.val)) := Proof.touches_is_overlap_or_full r start end_ hlen

#print axioms Proof.touches_is_overlap_or_full
EOF
cd /tmp/proof
LEAN_PATH="$lib:/tmp/proof" "$lean" --root=/tmp/proof -o /tmp/proof/Proof.olean Proof.lean
out=$(LEAN_PATH="$lib:/tmp/proof" "$lean" Check.lean | tr '\n' ' ')
printf '%s\n' "$out"
case "$out" in
  *"'Proof.touches_is_overlap_or_full' depends on axioms"*|*"'Proof.touches_is_overlap_or_full' does not depend on any axioms"*) ;;
  *) echo "no axiom profile for Proof.touches_is_overlap_or_full"; exit 1 ;;
esac
extra=$(printf '%s\n' "$out" | grep -o "\[[^]]*\]" | tr -d '[]' | tr ',' '\n' | sed 's/^ *//; s/ *$//' \
  | grep -vxE "propext|Classical.choice|Quot.sound|" || true)
if [ -n "$extra" ]; then
  echo "axioms beyond Lean's three: $extra"
  exit 1
fi
