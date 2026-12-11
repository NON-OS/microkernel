#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The commands that send a deployment plan, one creation per nonce. Each
initcode is written to DIR as NN-Contract.hex with its keccak-256 in
SHA3SUMS, and one `cast send --create` line per transaction is printed,
in nonce order, each pinned to its nonce so that a skipped or repeated
transaction fails instead of landing at another address. Nothing is sent
and no key is read: the signer is the option the sender adds in place of
SIGNER (a hardware wallet, for example).

  python3 -I tools/deploy_commands.py PLAN.json DIR"""

import json
import os
import sys

from eth_utils import keccak


def write(p, out):
    os.makedirs(out, exist_ok=True)
    lines, sums = [], []
    for tx in p["transactions"]:
        name = f"{tx['nonce'] - p['transactions'][0]['nonce']:02d}-{tx['contract']}.hex"
        data = tx["data"]
        with open(os.path.join(out, name), "w") as f:
            f.write(data + "\n")
        sums.append(f"{keccak(bytes.fromhex(data[2:])).hex()}  {name}")
        lines.append(f'cast send --rpc-url "$RPC_URL" SIGNER --from {p["deployer"]} '
                     f'--nonce {tx["nonce"]} --create "$(cat {name})"'
                     f"  # {tx['contract']} at {tx['address']}")
    with open(os.path.join(out, "SHA3SUMS"), "w") as f:
        f.write("\n".join(sums) + "\n")
    return lines


def main(argv):
    if len(argv) != 3:
        raise SystemExit(__doc__.rsplit("\n", 1)[-1].strip())
    with open(argv[1]) as f:
        p = json.load(f)
    print("\n".join(write(p, argv[2])))


if __name__ == "__main__":
    main(sys.argv)
