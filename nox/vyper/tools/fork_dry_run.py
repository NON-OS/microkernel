#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The deployment of the NOX set rehearsed on a fork of Ethereum mainnet
held inside this process (titanoboa): state is read from the node, nothing
is sent to it. deploy_plan.plan() runs the final checks of $NOX against the
live token, the thirteen creations are made in nonce order from the
deployer, every contract must land at its planned address, and
deploy_plan.self_check() must pass on the result.

Without CONFIG.json the configuration is the devnet one with a fresh
stand-in deployer and team (no treasury, review T1): the mainnet values
are owner decisions (docs/nox/mainnet-dossier.md), and the addresses then
differ from the mainnet ones. The node must serve state at BLOCK. Each
creation is measured as a transaction of its own (review G1) and its gas
reported under EIP-7623.

  python3 -I tools/fork_dry_run.py RPC_URL BLOCK [CONFIG.json]   prints JSON"""

import json
import os
import sys

import boa
from eth_utils import keccak

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import deploy_plan  # noqa: E402
import devnet  # noqa: E402


def creation_gas(initcode, execution):
    """The gas a creation transaction pays under EIP-7623 (Prague and later):
    21,000, then the larger of 4 per zero and 16 per nonzero initcode byte,
    32,000, 2 per initcode word and the execution, or the calldata floor of
    10 per zero and 40 per nonzero byte."""
    tokens = sum(4 if b else 1 for b in initcode)
    words = (len(initcode) + 31) // 32
    return 21000 + max(4 * tokens + 32000 + 2 * words + execution, 10 * tokens)


def dry_run(rpc, block, cfg=None):
    boa.fork(rpc, block_identifier=block, allow_dirty=True)
    stand_in = cfg is None
    if stand_in:
        cfg = devnet.config()
        me = str(boa.env.generate_address("stand-in deployer"))
        cfg.update({"deployer": me, "nonce": 0, "team": me})
    me = cfg["deployer"]
    boa.env.set_balance(me, 10**20)
    p = deploy_plan.plan(cfg)
    rows = []
    for tx in p["transactions"]:
        initcode = bytes.fromhex(tx["data"][2:])
        # Each creation as a transaction of its own (review G1): earlier
        # writes committed and the access sets empty.
        boa.env.evm.vm.state.lock_changes()
        boa.env.evm.reset_access_counters()
        addr, computation = boa.env.deploy(sender=me, bytecode=initcode)
        if computation.is_error:
            raise SystemExit(f"{tx['contract']} reverted at deploy: {computation.error}")
        if str(addr) != tx["address"]:
            raise SystemExit(f"{tx['contract']} landed at {addr}, planned {tx['address']}")
        code = bytes(boa.env.evm.get_code(addr))
        rows.append({"nonce": tx["nonce"], "contract": tx["contract"], "address": tx["address"],
                     "initcode_keccak": "0x" + keccak(bytes.fromhex(tx["data"][2:])).hex(),
                     "compiled_runtime_keccak": p["runtime_hashes"][tx["contract"]],
                     "deployed_runtime_keccak": "0x" + keccak(code).hex(), "bytes": len(code),
                     "gas": creation_gas(initcode, computation.get_gas_used())})
    deploy_plan.self_check(p)
    return {"block": block, "rpc_host": rpc.split("/")[2], "chain_id": boa.env.evm.patch.chain_id,
            "stand_in_config": stand_in, "total_gas": sum(r["gas"] for r in rows),
            "gas_rules": "Prague (titanoboa); creation calls no MODEXP, so Osaka prices it the same",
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
