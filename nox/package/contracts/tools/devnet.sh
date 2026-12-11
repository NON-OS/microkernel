#!/usr/bin/env bash
# Brings up the local devnet the devnet of the OS builds talk to: an anvil fork of
# Ethereum mainnet at a pinned block, run as chain 31337 on 127.0.0.1, with
# the work contracts deployed by the first local account and made fee exempt
# on the forked NOX. Nothing here reaches a real network except the reads the
# fork makes through NOX_FORK_RPC.
set -euo pipefail
cd "$(dirname "$0")/.."

: "${NOX_FORK_RPC:?set NOX_FORK_RPC to an Ethereum mainnet archive endpoint}"
BLOCK=26550773
LOCAL=http://127.0.0.1:8545
DEPLOYER=0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266
SAFE=0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc
NOX=0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA

anvil --fork-url "$NOX_FORK_RPC" --fork-block-number "$BLOCK" --chain-id 31337 \
    --host 127.0.0.1 --port 8545 --silent &
until cast chain-id --rpc-url "$LOCAL" >/dev/null 2>&1; do sleep 1; done

cast rpc anvil_setNonce "$DEPLOYER" 0x0 --rpc-url "$LOCAL" >/dev/null
forge script script/DeployDevnet.s.sol --rpc-url "$LOCAL" --broadcast \
    --unlocked --sender "$DEPLOYER" --slow >/dev/null

BOND=$(cast compute-address "$DEPLOYER" --nonce 0 | awk '{print $NF}')
WORK=$(cast compute-address "$DEPLOYER" --nonce 1 | awk '{print $NF}')
JURY=$(cast compute-address "$DEPLOYER" --nonce 2 | awk '{print $NF}')
REGISTRY=$(cast compute-address "$DEPLOYER" --nonce 3 | awk '{print $NF}')
PROOFS=$(cast compute-address "$DEPLOYER" --nonce 4 | awk '{print $NF}')
cast rpc anvil_impersonateAccount "$SAFE" --rpc-url "$LOCAL" >/dev/null
for c in "$BOND" "$WORK" "$JURY" "$REGISTRY" "$PROOFS"; do
    cast send "$NOX" 'setExemptions(address,bool,bool)' "$c" true true \
        --from "$SAFE" --unlocked --rpc-url "$LOCAL" >/dev/null
done
cast rpc anvil_stopImpersonatingAccount "$SAFE" --rpc-url "$LOCAL" >/dev/null

python3 - <<'PY'
import json
run = json.load(open("broadcast/DeployDevnet.s.sol/31337/run-latest.json"))
for tx, rc in zip(run["transactions"], run["receipts"]):
    print(f'{tx["contractName"]} {tx["contractAddress"]} block {int(rc["blockNumber"], 16)}')
PY
echo "exempt bond $(cast call "$NOX" 'feeExempt(address)(bool)' "$BOND" --rpc-url "$LOCAL")" \
    "settlement $(cast call "$NOX" 'feeExempt(address)(bool)' "$WORK" --rpc-url "$LOCAL")" \
    "jury $(cast call "$NOX" 'feeExempt(address)(bool)' "$JURY" --rpc-url "$LOCAL")" \
    "registry $(cast call "$NOX" 'feeExempt(address)(bool)' "$REGISTRY" --rpc-url "$LOCAL")" \
    "proof bounty $(cast call "$NOX" 'feeExempt(address)(bool)' "$PROOFS" --rpc-url "$LOCAL")"
echo "devnet up on $LOCAL (chain 31337); stop it with: kill %1"
wait
