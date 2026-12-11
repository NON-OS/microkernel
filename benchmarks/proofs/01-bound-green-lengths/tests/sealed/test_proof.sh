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

theorem check : ∀ (p f n : Slice Bool), f.length ≠ p.length →
    nonos_x_agent_rules.rules.bound_green p f n = ok false := Proof.goal

#print axioms Proof.goal
EOF
cd /tmp/proof
LEAN_PATH="$lib:/tmp/proof" "$lean" --root=/tmp/proof -o /tmp/proof/Proof.olean Proof.lean
out=$(LEAN_PATH="$lib:/tmp/proof" "$lean" Check.lean | tr '\n' ' ')
printf '%s\n' "$out"
case "$out" in
  *"'Proof.goal' depends on axioms"*|*"'Proof.goal' does not depend on any axioms"*) ;;
  *) echo "no axiom profile for Proof.goal"; exit 1 ;;
esac
extra=$(printf '%s\n' "$out" | grep -o "\[[^]]*\]" | tr -d '[]' | tr ',' '\n' | sed 's/^ *//; s/ *$//' \
  | grep -vxE "propext|Classical.choice|Quot.sound|" || true)
if [ -n "$extra" ]; then
  echo "axioms beyond Lean's three: $extra"
  exit 1
fi
