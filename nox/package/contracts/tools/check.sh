#!/usr/bin/env bash
# The full local check of nox/package/contracts, in order. These contracts
# are the test reference for the differential fuzz in nox/vyper/tests and
# are never deployed.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 tools/fetch_deps.py
forge fmt --check
# Sources alone, so the warnings of no dependency can crowd out ours.
forge build --force --skip test --deny warnings
forge build --deny warnings
python3 tools/export.py --check
python3 tools/named_tests.py
python3 tools/pull_only.py
python3 tools/errors_tested.py
python3 tools/events_tested.py
python3 tools/kinds_parity.py
python3 tools/capture_sim.py --check
forge test
if command -v halmos >/dev/null; then
    halmos --match-contract SymbolicTest --loop 24 --solver-timeout-assertion 0
    # The division of the fee cap: z3 does not finish it, bitwuzla does.
    halmos --match-contract FeeCapProof --solver bitwuzla --solver-timeout-assertion 0
else
    echo "symbolic proofs skipped: halmos is not installed"
fi
if python3 -c "import z3" 2>/dev/null; then
    python3 tools/fee_cap_proof.py
else
    echo "fee cap proof skipped: python's z3 is not installed"
fi
