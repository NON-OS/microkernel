#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The deployment of the shielded pool, planned for the deployer to send.

Run by the deployer only. This tool prints; it never signs, sends or
deploys, and holds no key. From a configuration:

  {"chain_id": 11155111, "deployer": "0x...", "nonce": 7,
   "verifier": "0x...", "verifier_code": "0x<its runtime code>",
   "token": "0x<NOX v2>", "empty_root": "0x<Poseidon2 empty root>"}

it compiles NoxShieldPool with the pinned vyper, checks the configuration
(the empty root canonical and not zero, the code of the verifier given in full),
builds the unsigned deployment transaction and predicts the address of the pool,
then dry-runs the constructor on a local EVM with the code of the verifier placed
at its address, so a constructor that would refuse is caught before
anything is sent. `self_check(plan, code)` checks a deployed pool code
against the plan: the planned runtime, then its immutable data. Usage:
  shield_plan.py CONFIG.json > PLAN.json"""

import json
import os
import subprocess
import sys

import boa
import rlp
from eth_abi import encode
from eth_utils import keccak, to_checksum_address

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SRC = os.path.join(ROOT, "src")
P = 2**64 - 2**32 + 1


class PlanError(ValueError):
    pass


def compiled(fmt):
    return bytes.fromhex(subprocess.run(
        ["vyper", "-p", SRC, "-f", fmt, os.path.join(SRC, "NoxShieldPool.vy")],
        capture_output=True, text=True, check=True).stdout.strip().removeprefix("0x"))


def address_at(deployer, nonce):
    return to_checksum_address(keccak(rlp.encode([bytes.fromhex(deployer[2:]), nonce]))[12:])


def _bytes(hexstr, n=None, what="value"):
    b = bytes.fromhex(hexstr.removeprefix("0x"))
    if n is not None and len(b) != n:
        raise PlanError(f"{what} must be {n} bytes")
    return b


def check(cfg):
    """The configuration, refused where it could not be what it claims."""
    root = _bytes(cfg["empty_root"], 32, "empty_root")
    x = int.from_bytes(root, "big")
    if x == 0:
        raise PlanError("empty_root is zero: use the Poseidon2 empty root NON-OS/STARKs publishes")
    if any((x >> (64 * i)) & (2**64 - 1) >= P for i in range(4)):
        raise PlanError("empty_root is not a canonical Goldilocks word")
    code = _bytes(cfg["verifier_code"], what="verifier_code")
    if not code:
        raise PlanError("verifier_code is empty")
    for k in ("deployer", "verifier", "token"):
        _bytes(cfg[k], 20, k)
    if not isinstance(cfg["nonce"], int) or cfg["nonce"] < 0:
        raise PlanError("nonce must be a non-negative integer")
    return root, code


def plan(cfg):
    root, code = check(cfg)
    verifier, token = to_checksum_address(cfg["verifier"]), to_checksum_address(cfg["token"])
    args = encode(["address", "bytes32", "address", "bytes32"], [verifier, keccak(code), token, root])
    data = compiled("bytecode") + args
    pool = address_at(to_checksum_address(cfg["deployer"]), cfg["nonce"])
    out = {
        "chain_id": cfg["chain_id"],
        "transactions": [{"from": to_checksum_address(cfg["deployer"]), "nonce": cfg["nonce"], "to": None,
                          "value": 0, "data": "0x" + data.hex()}],
        "pool": pool,
        "runtime": "0x" + compiled("bytecode_runtime").hex(),
        "verifier": verifier,
        "verifier_codehash": "0x" + keccak(code).hex(),
        "token": token,
        "empty_root": "0x" + root.hex(),
    }
    dry_run(out, code)
    return out


def dry_run(out, verifier_code):
    """The constructor on a local EVM, from the deployer at its nonce, with the
    the code of the verifier at its address: what the chain will run, nothing sent."""
    with boa.env.anchor():
        boa.env.set_code(out["verifier"], verifier_code)
        tx = out["transactions"][0]
        boa.env.evm.vm.state.set_nonce(bytes.fromhex(tx["from"][2:]), tx["nonce"])
        addr, computation = boa.env.deploy(sender=tx["from"], bytecode=bytes.fromhex(tx["data"][2:]))
        if computation.is_error:
            raise PlanError("the constructor refuses this configuration in the dry run")
        if to_checksum_address(str(addr)) != out["pool"]:
            raise PlanError("the dry run deployed at an unexpected address")
        if not self_check(out, boa.env.get_code(addr)):
            raise PlanError("the dry run's runtime code differs from the plan's")


def self_check(p, code):
    """True when the code at the address of the pool is exactly the planned
    runtime code followed by its three immutables (verifier, token, empty
    root), each a 32-byte word, as vyper lays them out."""
    runtime = bytes.fromhex(p["runtime"][2:])
    tail = code[len(runtime):]
    words = {tail[i : i + 32] for i in range(0, len(tail), 32)}
    want = {bytes(12) + bytes.fromhex(p["verifier"][2:]), bytes(12) + bytes.fromhex(p["token"][2:]),
            bytes.fromhex(p["empty_root"][2:])}
    return code[: len(runtime)] == runtime and len(tail) == 96 and words == want


if __name__ == "__main__":
    with open(sys.argv[1]) as f:
        json.dump(plan(json.load(f)), sys.stdout, indent=1)
        print()
