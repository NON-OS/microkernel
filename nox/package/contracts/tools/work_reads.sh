#!/usr/bin/env bash
# The answers of the chain to the install gate two reads after a paid
# install on the devnet (tools/devnet.sh, then tools/paid_install.sh): the
# Purchased the order of the log, listing and buyer, then the raw return data of
# listingOf (view 80) and orderOf (view 82) at NoxWorkSettlement. Written as
# "name hex" lines to the path given, as market_proofs' devnet fixture.
set -euo pipefail
cd "$(dirname "$0")/.."

OUT=${1:?give the path the reads are written to}
LOCAL=http://127.0.0.1:8545
WORK=0xe7f1725E7734CE288F8367e1Bb143E90bb3F0512
[ "$(cast chain-id --rpc-url "$LOCAL")" = 31337 ] || { echo "no devnet on $LOCAL" >&2; exit 1; }

BUY=$(python3 -c '
import json
run = json.load(open("broadcast/PaidInstallDevnet.s.sol/31337/run-latest.json"))
print([t["hash"] for t in run["transactions"] if t["function"] and t["function"].startswith("buy(")][-1])')
PURCHASED=$(cast keccak 'Purchased(bytes32,bytes32,address,uint256,bool)')
read -r ORDER LISTING BUYER < <(cast rpc eth_getTransactionReceipt "$BUY" --rpc-url "$LOCAL" \
    | python3 -c '
import json, sys
logs = json.load(sys.stdin)["logs"]
t = [l["topics"] for l in logs if l["topics"][0] == sys.argv[1]][0]
print(t[1], t[2], t[3])' "$PURCHASED")
{
    echo "order ${ORDER#0x}"
    echo "listing ${LISTING#0x}"
    echo "buyer ${BUYER#0x}"
    echo "listing_words $(cast call "$WORK" "$(cast calldata 'listingOf(bytes32)' "$LISTING")" --rpc-url "$LOCAL" | sed 's/^0x//')"
    echo "order_words $(cast call "$WORK" "$(cast calldata 'orderOf(bytes32)' "$ORDER")" --rpc-url "$LOCAL" | sed 's/^0x//')"
} > "$OUT"
echo "work reads: order $ORDER, listing $LISTING, in $OUT"
