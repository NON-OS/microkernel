#!/usr/bin/env bash
# What CI runs for nox/package/contracts, in order. The fork suite runs only
# when NOX_FORK_RPC names an Ethereum mainnet endpoint.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 tools/fetch_deps.py
forge fmt --check
# Sources alone, so the warnings of no dependency can crowd out ours.
forge build --force --skip test --skip script --deny warnings
forge build --deny warnings
python3 tools/export.py --check
python3 tools/named_tests.py
python3 tools/pull_only.py
python3 tools/errors_tested.py
python3 tools/events_tested.py
python3 tools/kinds_parity.py
python3 tools/doc_numbers.py
python3 tools/capture_sim.py --check
forge test --no-match-path 'test/fork/*'
if command -v halmos >/dev/null; then
    halmos --match-contract SymbolicTest --loop 24 --solver-timeout-assertion 0
else
    echo "symbolic proofs skipped: halmos is not installed"
fi
if [ -n "${NOX_FORK_RPC:-}" ]; then
    forge test --match-path 'test/fork/*'
else
    echo "fork suite skipped: NOX_FORK_RPC is not set"
fi
