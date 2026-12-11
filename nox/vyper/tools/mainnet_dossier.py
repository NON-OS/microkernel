#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The deployment dossier of the NOX set for a configuration, worked out in
a local titanoboa EVM only: nothing is sent to any network. For each of the
thirteen transactions deploy_plan.plan() builds, in nonce order, it gives the
predicted address, the keccak-256 of the initcode the deployer signs, the
keccak-256 of the compiled runtime, and the pin the OS carries for the
address (nonos_nox_config): the keccak-256 of the full deployed runtime,
immutables included.

A contract whose immutables hold the time of its deploy block cannot be
pinned before that block. The set is deployed twice, a week apart; a
contract whose runtime differs between the two is reported "after deploy":
its pin is read from the chain once deployed and checked against the
compiled runtime and the configured arguments. Today these are
NoxMachineBond, NoxWorkSettlement and NoxChunkEscrow, whose cap
schedule (settle_ledger.vy) starts at its deploy time, and NoxJury, which
holds the genesis end of the bond (review J2).

The token at the configured address is replaced by the test token of
tests/harness in the local EVM, so constructors that read it can run; the
final checks of $NOX are read on chain by deploy_plan.final_ok, not here.

  python3 -I tools/mainnet_dossier.py CONFIG.json [CHAIN_ID]   prints JSON"""

import json
import os
import sys

import boa
from boa.util.abi import Address
from eth.db.backends.memory import MemoryDB
from eth.db.journal import JournalDB
from eth_utils import keccak

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import deploy_plan  # noqa: E402
import escrow_pins  # noqa: E402
import fork_dry_run  # noqa: E402

WEEK = 7 * 86400
T0 = 1_800_000_000
BLOCK_S = 12


def _creation(deployer, initcode):
    """One creation with empty access sets (review G1), the access journal
    swapped and restored so the checkpoints of the anchor around it stay;
    a fresh contract has no earlier write to commit. Returns the address
    and its gas under EIP-7623 (fork_dry_run.creation_gas)."""
    db = boa.env.evm.vm.state._account_db
    assert hasattr(db, "_journal_accessed_state"), "py-evm access journal moved"
    saved = db._journal_accessed_state
    db._journal_accessed_state = JournalDB(MemoryDB())
    try:
        addr, computation = boa.env.deploy(sender=deployer, bytecode=initcode)
    finally:
        db._journal_accessed_state = saved
    if computation.is_error:
        raise SystemExit(f"creation at {addr} reverted: {computation.error}")
    return addr, fork_dry_run.creation_gas(initcode, computation.get_gas_used())


def deployed(cfg, chain_id, t0):
    """The plan and the runtime each contract holds once deployed from it at
    times t0 + BLOCK_S * (i + 1)."""
    patch = boa.env.evm.patch
    with boa.env.anchor():
        patch.chain_id, patch.timestamp = chain_id, t0
        token = boa.load_partial(escrow_pins.TOKEN)
        boa.env.set_code(Address(cfg["token"]), boa.env.get_code(token.deploy(0).address))
        p = deploy_plan.plan(dict(cfg, token_final_required=False))
        boa.env.evm.vm.state.set_nonce(bytes.fromhex(p["deployer"][2:]), int(cfg["nonce"]))
        code, gas = {}, {}
        for i, tx in enumerate(p["transactions"]):
            patch.timestamp = t0 + BLOCK_S * (i + 1)
            addr, gas[tx["contract"]] = _creation(p["deployer"], bytes.fromhex(tx["data"][2:]))
            if str(addr) != tx["address"]:
                raise SystemExit(f"{tx['contract']} landed at {addr}, planned {tx['address']}")
            code[tx["contract"]] = bytes(boa.env.get_code(addr))
    return p, code, gas


def dossier(cfg, chain_id=1):
    p, first, gas = deployed(cfg, chain_id, T0)
    _, later, _ = deployed(cfg, chain_id, T0 + WEEK)
    rows = []
    for tx in p["transactions"]:
        name = tx["contract"]
        compiled = p["runtime_hashes"][name]
        if not first[name].startswith(bytes.fromhex(deploy_plan.compiled(name, "bytecode_runtime")[2:])):
            raise SystemExit(f"{name}: deployed runtime does not start with the compiled one")
        fixed = first[name] == later[name]
        rows.append({
            "nonce": tx["nonce"], "contract": name, "address": tx["address"],
            "initcode_keccak": "0x" + keccak(bytes.fromhex(tx["data"][2:])).hex(),
            "compiled_runtime_keccak": compiled,
            "pin": "0x" + keccak(first[name]).hex() if fixed else "after deploy",
            "bytes": len(first[name]), "creation_gas": gas[name],
        })
    return {"chain_id": chain_id, "deployer": p["deployer"],
            "genesis_releases": p["genesis_releases"], "transactions": rows}


def main(argv):
    if len(argv) not in (2, 3):
        raise SystemExit(__doc__.rsplit("\n", 1)[-1].strip())
    with open(argv[1]) as f:
        cfg = json.load(f)
    chain_id = int(argv[2]) if len(argv) == 3 else 1
    json.dump(dossier(cfg, chain_id), sys.stdout, indent=2)
    print()


if __name__ == "__main__":
    main(sys.argv)
