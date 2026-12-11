#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The balance snapshot NOX v2 is claimed against, for the deployer.

Input: the balances of the old NOX token at one block, as JSON
{"block": N, "total_supply": S, "balances": {"0x..": amount, ...},
"contracts": {"0x..": "what it is", ...}}, read by the deployer from the
chain (every Transfer up to that block, or balanceOf of every holder at it;
eth_getCode of every holder at it). The block is chosen after a public
announcement of the snapshot, so no balance can be arranged for it.
"contracts" names every holder with code (AMM pairs, the old token Safe,
bridges, exchange wallets) and may be empty, never absent: a contract v2
is claimable only to that same address, which for a pair, a burn address or
a contract with no way to call claim and move v2 means it stays locked, so
the deployer sees each one before deploying. Refused unless every address
appears once, every amount is positive, every named contract is a holder,
the amounts sum to exactly the old total supply at that block (v2 supply
is that sum, so no v2 is created that no old balance backs) and the supply
is below MAX_SUPPLY, the bound NoxToken enforces. Output: the Merkle root
NoxClaim checks (leaves
keccak256(keccak256(abi.encode(address, uint256))), pairs hashed sorted, as
The MerkleProof of OpenZeppelin folds them), the block, the supply, and each
address proof, and the contracts with their balances, largest first.
Anyone holding the same chain data recomputes the same root.

Usage: snapshot_root.py BALANCES.json > SNAPSHOT.json"""

import json
import sys

from eth_abi import encode
from eth_utils import keccak, to_checksum_address

# NoxToken.MAX_SUPPLY: below 2^61 units of 1e9 base units, so a shielded
# note of 1e9-unit values range-checked below 2^61 holds the whole supply,
# and six such values sum below the field modulus.
MAX_SUPPLY = 2**61 * 10**9


def leaf(account, amount):
    return keccak(keccak(encode(["address", "uint256"], [account, amount])))


def levels(leaves):
    out = [sorted(leaves)]
    while len(out[-1]) > 1:
        lv, up = out[-1], []
        for i in range(0, len(lv), 2):
            a, b = lv[i], lv[i + 1] if i + 1 < len(lv) else lv[i]
            up.append(keccak(min(a, b) + max(a, b)))
        out.append(up)
    return out


def proof_of(tree, h):
    i, out = tree[0].index(h), []
    for lv in tree[:-1]:
        j = i ^ 1
        out.append(lv[j] if j < len(lv) else lv[i])
        i //= 2
    return out


def snapshot(data):
    balances = {}
    for a, v in data["balances"].items():
        acct, amount = to_checksum_address(a), int(v)
        if acct in balances:
            raise SystemExit(f"{acct} appears twice")
        if amount <= 0:
            raise SystemExit(f"{acct} has no positive balance")
        balances[acct] = amount
    total = sum(balances.values())
    if total != int(data["total_supply"]):
        raise SystemExit(f"balances sum to {total}, not the total supply {data['total_supply']}")
    if total >= MAX_SUPPLY:
        raise SystemExit(f"supply {total} is not below {MAX_SUPPLY}")
    contracts = {}
    for a, label in data["contracts"].items():
        acct = to_checksum_address(a)
        if acct not in balances or acct in contracts:
            raise SystemExit(f"contract {acct} is not a holder, or is named twice")
        contracts[acct] = str(label)
    hashed = {a: leaf(a, v) for a, v in balances.items()}
    tree = levels(list(hashed.values()))
    return {
        "block": int(data["block"]),
        "supply": total,
        "root": "0x" + tree[-1][0].hex(),
        "claims": {a: {"amount": v, "proof": ["0x" + p.hex() for p in proof_of(tree, hashed[a])]}
                   for a, v in balances.items()},
        "contracts": [{"address": a, "what": w, "amount": balances[a]}
                      for a, w in sorted(contracts.items(), key=lambda x: -balances[x[0]])],
    }


if __name__ == "__main__":
    with open(sys.argv[1]) as f:
        print(json.dumps(snapshot(json.load(f)), indent=1))
