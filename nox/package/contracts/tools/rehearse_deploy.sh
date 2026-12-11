#!/usr/bin/env bash
# Rehearses the deployment of the owner exactly as spec/DEPLOY.md runs it, on a
# local anvil fork of Ethereum mainnet kept at chain id 1 on 127.0.0.1:
# a 7-day TimelockController that only the project Safe drives, then
# script/Deploy.s.sol with --broadcast, all from an impersonated throwaway
# address. Nothing is sent to any real network; the fork reads mainnet
# state through NOX_FORK_RPC and keeps every write local.
set -euo pipefail
cd "$(dirname "$0")/.."

: "${NOX_FORK_RPC:?set NOX_FORK_RPC to an Ethereum mainnet archive endpoint}"
LOCAL=http://127.0.0.1:8546
SAFE=0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc
DEPLOYER=0x000000000000000000000000000000000000d310

anvil --fork-url "$NOX_FORK_RPC" --fork-block-number 26550773 --chain-id 1 \
    --host 127.0.0.1 --port 8546 --auto-impersonate --silent &
ANVIL=$!
trap 'kill $ANVIL' EXIT
until cast chain-id --rpc-url "$LOCAL" >/dev/null 2>&1; do sleep 1; done
cast rpc anvil_setBalance "$DEPLOYER" 0x56BC75E2D63100000 --rpc-url "$LOCAL" >/dev/null

TIMELOCK=$(forge create --rpc-url "$LOCAL" --unlocked --from "$DEPLOYER" --broadcast --json \
    lib/openzeppelin-contracts/contracts/governance/TimelockController.sol:TimelockController \
    --constructor-args 604800 "[$SAFE]" "[$SAFE]" 0x0000000000000000000000000000000000000000 \
    | python3 -c 'import json,sys; print(json.load(sys.stdin)["deployedTo"])')

export NOX_CHAIN_ID=1
export NOX_TOKEN=0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA
export NOX_SAFE=$SAFE
export NOX_TIMELOCK=$TIMELOCK
export NOX_GUARDIAN=0x000000000000000000000000000000000000d311
export NOX_TREASURY=0x000000000000000000000000000000000000d312
export NOX_MIN_BOND=1000000000000000000000
export NOX_BOND_CAP=100000000000000000000000
export NOX_SETTLE_CAP=100000000000000000000000
export NOX_FEE_BPS=500
export NOX_JURY_FEE=50000000000000000000
export NOX_ANCHOR_STAKE=100000000000000000000

forge script script/Deploy.s.sol --rpc-url "$LOCAL" --unlocked --sender "$DEPLOYER" \
    --broadcast --slow 2>&1 | grep -E "^ +(bond|settlement|jury|release registry|proof bounty|the token Safe)"
echo "timelock $TIMELOCK, delay $(cast call "$TIMELOCK" 'getMinDelay()(uint256)' --rpc-url "$LOCAL")"
echo "deployer nonce after: $(cast nonce "$DEPLOYER" --rpc-url "$LOCAL")"
