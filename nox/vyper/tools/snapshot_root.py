#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The balance snapshot NOX v2 is claimed against, for the deployer.

Input: the balances of the old NOX token at one block, as JSON
{"block": N, "total_supply": S, "balances": {"0x..": amount, ...}}, read by
the deployer from the chain (every Transfer up to that block, or balanceOf of
every holder at it). Refused unless every address appears once, every amount
is positive, and the amounts sum to exactly the old total supply at that
block: the supply of v2 is that sum, so no v2 is created that no old balance
backs. Output: the Merkle root NoxClaim checks (leaves
keccak256(keccak256(abi.encode(address, uint256))), pairs hashed sorted, as
The MerkleProof of OpenZeppelin folds them), the block, the supply, and each
the proof of the address. Anyone holding the same chain data recomputes the same
root.

Usage: snapshot_root.py BALANCES.json > SNAPSHOT.json"""

import json
import sys

from eth_abi import encode
from eth_utils import keccak, to_checksum_address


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
    hashed = {a: leaf(a, v) for a, v in balances.items()}
    tree = levels(list(hashed.values()))
    return {
        "block": int(data["block"]),
        "supply": total,
        "root": "0x" + tree[-1][0].hex(),
        "claims": {a: {"amount": v, "proof": ["0x" + p.hex() for p in proof_of(tree, hashed[a])]}
                   for a, v in balances.items()},
    }


if __name__ == "__main__":
    with open(sys.argv[1]) as f:
        print(json.dumps(snapshot(json.load(f)), indent=1))
