# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The RLP header of a block, from the JSON a node gives for it
(eth_getBlockByNumber): the proof block_mix.vy reads the RANDAO mix of a
block from. The keccak of the header must be the hash of the block; a
header field this list does not know is refused, not left out."""

import json
import sys
import urllib.request

from eth_hash.auto import keccak

# In order, with each field a number or bytes; London to Osaka.
FIELDS = [("parentHash", 0), ("sha3Uncles", 0), ("miner", 0), ("stateRoot", 0),
          ("transactionsRoot", 0), ("receiptsRoot", 0), ("logsBloom", 0), ("difficulty", 1),
          ("number", 1), ("gasLimit", 1), ("gasUsed", 1), ("timestamp", 1), ("extraData", 0),
          ("mixHash", 0), ("nonce", 0), ("baseFeePerGas", 1), ("withdrawalsRoot", 0),
          ("blobGasUsed", 1), ("excessBlobGas", 1), ("parentBeaconBlockRoot", 0),
          ("requestsHash", 0)]
NOT_HEADER = {"hash", "size", "totalDifficulty", "transactions", "uncles", "withdrawals",
              "sealFields", "author"}


def rlp(x):
    """RLP of bytes, a number, or a list of them."""
    if isinstance(x, list):
        body = b"".join(rlp(i) for i in x)
        return _prefix(len(body), 192) + body
    if isinstance(x, int):
        x = x.to_bytes((x.bit_length() + 7) // 8, "big")
    if len(x) == 1 and x[0] < 128:
        return x
    return _prefix(len(x), 128) + x


def _prefix(size, base):
    if size < 56:
        return bytes([base + size])
    n = size.to_bytes((size.bit_length() + 7) // 8, "big")
    return bytes([base + 55 + len(n)]) + n


def encode(block):
    """The RLP header of a block given as node JSON; raises when a field is
    unknown or its keccak is not the hash of the block."""
    unknown = set(block) - NOT_HEADER - {k for k, _ in FIELDS}
    if unknown:
        raise ValueError(f"header fields not known: {sorted(unknown)}")
    out = []
    for i, (k, number) in enumerate(FIELDS):
        if k not in block:
            if any(f in block for f, _ in FIELDS[i:]):
                raise ValueError(f"header field {k} missing before a later one")
            break
        v = bytes.fromhex(block[k][2:].rjust(2 * ((len(block[k]) - 1) // 2), "0"))
        out.append(int.from_bytes(v, "big") if number else v)
    hd = rlp(out)
    if "0x" + keccak(hd).hex() != block["hash"]:
        raise ValueError(f"header of block {block['number']} does not hash to its hash")
    return hd


def fetch(url, n):
    """The RLP header of block n, from the node at url."""
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "eth_getBlockByNumber",
                       "params": [hex(n), False]}).encode()
    req = urllib.request.Request(url, body, {"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return encode(json.load(r)["result"])


if __name__ == "__main__":
    print("0x" + fetch(sys.argv[1], int(sys.argv[2], 0)).hex())
