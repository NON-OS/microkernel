#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Read-only checks of the NOX set on a live chain, on each side of the
deployment. The chain is forked into a local titanoboa EVM at BLOCK (the
latest block when left out); nothing is sent to the node.

plan: CONFIG.json made into PLAN.json against the chain, as $NOX is read
there: deploy_plan.plan() runs the final checks of the token, deploys the
thirteen contracts in the fork only and checks them.
before: the deployer has sent exactly the nonces before the plan, every
planned address holds no code, and the token passes its final checks.
after: every planned address holds the planned runtime and its immutables
and deploy_plan.self_check passes; then, per contract, the keccak-256 of
the deployed code, the pin of its slot in nonos_nox_config.

  python3 -I tools/verify_deployment.py plan CONFIG.json RPC_URL [BLOCK]
  python3 -I tools/verify_deployment.py before|after PLAN.json RPC_URL [BLOCK]
print JSON and exit non-zero on the first difference"""

import json
import os
import sys

import boa
from boa.util.abi import Address
from eth_utils import keccak

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import deploy_plan  # noqa: E402


def before(p):
    """The chain is ready for plan `p`: raises on the first difference."""
    txs = p["transactions"]
    me = bytes.fromhex(p["deployer"][2:])
    sent = boa.env.evm.vm.state.get_nonce(me)
    if sent != txs[0]["nonce"]:
        raise SystemExit(f"deployer nonce is {sent}, the plan starts at {txs[0]['nonce']}")
    for tx in txs:
        if boa.env.evm.get_code(Address(tx["address"])):
            raise SystemExit(f"{tx['contract']}: {tx['address']} already holds code")
    c = p["config"]
    deploy_plan.token_ok(c["token"], c.get("token_final_required", True))
    return {"deployer_nonce": sent, "addresses_empty": len(txs), "token": "passed"}


def after(p):
    """The chain holds plan `p`: raises on the first difference, then
    returns the pin of each deployed contract."""
    checks = deploy_plan.self_check(p)
    pins = []
    for tx in p["transactions"]:
        code = bytes(boa.env.evm.get_code(Address(tx["address"])))
        pins.append({"contract": tx["contract"], "address": tx["address"], "bytes": len(code),
                     "deployed_runtime_keccak": "0x" + keccak(code).hex()})
    return {"self_check": len(checks), "pins": pins}


def main(argv):
    if len(argv) not in (4, 5) or argv[1] not in ("plan", "before", "after"):
        raise SystemExit(__doc__.split("\n\n")[-1].strip())
    with open(argv[2]) as f:
        p = json.load(f)  # a configuration in plan mode, else a plan
    # No disk cache: every read comes from the node asked. A cache keyed by
    # chain and block number would answer for another chain of the same id
    # (a local fork rehearsed earlier) with the code that chain had.
    boa.fork(argv[3], block_identifier=int(argv[4]) if len(argv) == 5 else "latest", cache_dir=None)
    if argv[1] == "plan":
        out = deploy_plan.plan(p)
    else:
        out = (before if argv[1] == "before" else after)(p)
        out.update({"block": boa.env.evm.patch.block_number, "chain_id": boa.env.evm.patch.chain_id})
    json.dump(out, sys.stdout, indent=1)
    print()


if __name__ == "__main__":
    main(sys.argv)
