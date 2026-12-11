#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# The old NOX token powers, read from chain and exercised on a local fork:
# why the NOX set uses NOX v2 (docs/threat-model.md). Read-only against the
# RPC given; the one write is sent to a local anvil fork, never to a network.
#
# Usage: check_old_token.sh RPC_URL BLOCK
# Needs cast and anvil (foundry). Exits non-zero if any finding differs.

set -euo pipefail
R=${1:?RPC_URL}
B=${2:?BLOCK}
T=0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA
SAFE=0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc
STRANGER=0x00000000000000000000000000000000000Bad01
IMPL_SLOT=0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc
PORT=${ANVIL_PORT:-8611}
L=http://127.0.0.1:$PORT

case "$R" in
  *127.0.0.1*|*localhost*|*0.0.0.0*|*"[::1]"*) echo "refused: RPC_URL must be the chain, not a local endpoint"; exit 2 ;;
esac
[ "$R" != "$L" ] || { echo "refused: RPC_URL is the fork"; exit 2; }
case "$L" in http://127.0.0.1:*) ;; *) echo "refused: the fork must be local"; exit 2 ;; esac

call() { cast call "$T" "$@" --block "$B" --rpc-url "$R"; }
want() { [ "$2" = "$3" ] || { echo "FAIL $1: $2 (expected $3)"; exit 1; }; echo "ok   $1: $2"; }

want "version" "$(call 'noxVersion()(string)')" '"NONOS_NOX_MAINNET_V3_1"'
impl=0x$(cast storage "$T" "$IMPL_SLOT" --block "$B" --rpc-url "$R" | cut -c27-)
echo "     implementation (ERC-1967): $impl"
want "UUPS" "$(call 'UPGRADE_INTERFACE_VERSION()(string)')" '"5.0.0"'
up=$(call 'UPGRADER_ROLE()(bytes32)')
want "Safe holds UPGRADER_ROLE" "$(call 'hasRole(bytes32,address)(bool)' "$up" "$SAFE")" true
want "Safe holds DEFAULT_ADMIN_ROLE" \
  "$(call 'hasRole(bytes32,address)(bool)' 0x$(printf '0%.0s' {1..64}) "$SAFE")" true
want "Safe threshold" "$(cast call "$SAFE" 'getThreshold()(uint256)' --block "$B" --rpc-url "$R")" 3
echo "     total supply at $B: $(call 'totalSupply()(uint256)')"

anvil --fork-url "$R" --fork-block-number "$B" --port "$PORT" --silent &
A=$!
trap 'kill $A 2>/dev/null' EXIT
for _ in $(seq 1 60); do cast block-number --rpc-url "$L" >/dev/null 2>&1 && break; sleep 1; done
for who in "$SAFE" "$STRANGER"; do
  cast rpc anvil_setBalance "$who" 0x8AC7230489E80000 --rpc-url "$L" >/dev/null
  cast rpc anvil_impersonateAccount "$who" --rpc-url "$L" >/dev/null
done
if cast send "$T" 'upgradeToAndCall(address,bytes)' "$impl" 0x --from "$STRANGER" --unlocked \
  --rpc-url "$L" >/dev/null 2>&1; then
  echo "FAIL a stranger upgraded the token"; exit 1
fi
echo "ok   fork: an upgrade from any other address reverts"
st=$(cast send "$T" 'upgradeToAndCall(address,bytes)' "$impl" 0x --from "$SAFE" --unlocked \
  --rpc-url "$L" --json | python3 -c 'import json,sys; print(int(json.load(sys.stdin)["status"], 16))')
want "fork: the Safe upgrades the token" "$st" 1
