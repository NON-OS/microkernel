#!/usr/bin/env bash
# A paid install on the devnet tools/devnet.sh is serving: funds the local
# owner and buyer accounts from the forked Uniswap pair (impersonated on the
# fork only), runs script/PaidInstallDevnet.s.sol, and writes the chain
# receipt for the buy to the path given, for the receipt check of the OS.
set -euo pipefail
cd "$(dirname "$0")/.."

OUT=${1:?give the path the buy receipt is written to}
LOCAL=http://127.0.0.1:8545
NOX=0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA
PAIR=0x07CE5889D2EB681Af3bD61db24Ab2602c502Bd1B
OWNER=0x70997970C51812dc3A010C7d01b50e0d17dc79C8
BUYER=0x3C44CdDdB6a900fa2b585dd299e03d12FA4293BC

[ "$(cast chain-id --rpc-url "$LOCAL")" = 31337 ] || { echo "no devnet on $LOCAL" >&2; exit 1; }
cast rpc anvil_impersonateAccount "$PAIR" --rpc-url "$LOCAL" >/dev/null
cast rpc anvil_setBalance "$PAIR" 0x56BC75E2D63100000 --rpc-url "$LOCAL" >/dev/null
for who in "$OWNER:1000000000000000000000" "$BUYER:25000000000000000000"; do
    cast send "$NOX" 'transfer(address,uint256)' "${who%%:*}" "${who#*:}" \
        --from "$PAIR" --unlocked --rpc-url "$LOCAL" >/dev/null
done
cast rpc anvil_stopImpersonatingAccount "$PAIR" --rpc-url "$LOCAL" >/dev/null

forge script script/PaidInstallDevnet.s.sol --rpc-url "$LOCAL" --broadcast --unlocked \
    --sender "$OWNER" --slow >/dev/null
BUY=$(python3 -c '
import json
run = json.load(open("broadcast/PaidInstallDevnet.s.sol/31337/run-latest.json"))
print([t["hash"] for t in run["transactions"] if t["function"] and t["function"].startswith("buy(")][-1])')
cast rpc eth_getTransactionReceipt "$BUY" --rpc-url "$LOCAL" > "$OUT"
echo "paid install: buy $BUY, receipt in $OUT"
