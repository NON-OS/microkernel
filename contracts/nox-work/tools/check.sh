#!/usr/bin/env bash
# What CI runs for contracts/nox-work, in order. The fork suite runs only
# when NOX_FORK_RPC names an Ethereum mainnet endpoint.
set -euo pipefail
cd "$(dirname "$0")/.."

python3 tools/fetch_deps.py
forge fmt --check
# Sources alone, so the warnings of no dependency can crowd out ours.
forge build --force --skip test --skip script --deny warnings
forge build --deny warnings
forge test --no-match-path 'test/fork/*'
if [ -n "${NOX_FORK_RPC:-}" ]; then
    forge test --match-path 'test/fork/*'
else
    echo "fork suite skipped: NOX_FORK_RPC is not set"
fi
