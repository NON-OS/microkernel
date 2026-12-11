#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The deployment of the NOX set rehearsed on a fork of Ethereum mainnet
held inside this process (titanoboa): state is read from the node, nothing
is sent to it. deploy_plan.plan() runs the final checks of $NOX against the
live token, the twelve creations are made in nonce order from the
deployer, every contract must land at its planned address, and
deploy_plan.self_check() must pass on the result.

Without CONFIG.json the configuration is the devnet one with a fresh
stand-in deployer, treasury and team: the mainnet values are owner
decisions (docs/nox/mainnet-dossier.md), and the addresses then differ
from the mainnet ones. The node must serve state at BLOCK.

  python3 -I tools/fork_dry_run.py RPC_URL BLOCK [CONFIG.json]   prints JSON"""

import json
import os
import sys

import boa
from eth_utils import keccak

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import deploy_plan  # noqa: E402
import devnet  # noqa: E402


def dry_run(rpc, block, cfg=None):
    boa.fork(rpc, block_identifier=block, allow_dirty=True)
    stand_in = cfg is None
    if stand_in:
        cfg = devnet.config()
        me = str(boa.env.generate_address("stand-in deployer"))
        cfg.update({"deployer": me, "nonce": 0, "treasury": me, "team": me})
    me = cfg["deployer"]
    boa.env.set_balance(me, 10**20)
    p = deploy_plan.plan(cfg)
    rows = []
    for tx in p["transactions"]:
        with boa.env.prank(me):
            addr, _ = boa.env.deploy_code(bytecode=bytes.fromhex(tx["data"][2:]))
        if str(addr) != tx["address"]:
            raise SystemExit(f"{tx['contract']} landed at {addr}, planned {tx['address']}")
        code = bytes(boa.env.evm.get_code(addr))
        rows.append({"nonce": tx["nonce"], "contract": tx["contract"], "address": tx["address"],
                     "initcode_keccak": "0x" + keccak(bytes.fromhex(tx["data"][2:])).hex(),
                     "compiled_runtime_keccak": p["runtime_hashes"][tx["contract"]],
                     "deployed_runtime_keccak": "0x" + keccak(code).hex(), "bytes": len(code)})
    deploy_plan.self_check(p)
    return {"block": block, "chain_id": boa.env.evm.patch.chain_id, "stand_in_config": stand_in,
            "deployer": p["deployer"], "rows": rows, "self_check": "passed"}


def main(argv):
    if len(argv) not in (3, 4):
        raise SystemExit(__doc__.rsplit("\n", 1)[-1].strip())
    cfg = None
    if len(argv) == 4:
        with open(argv[3]) as f:
            cfg = json.load(f)
    json.dump(dry_run(argv[1], int(argv[2]), cfg), sys.stdout, indent=1)
    print()


if __name__ == "__main__":
    main(sys.argv)
