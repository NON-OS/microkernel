# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxProofBounty on the test bond (tests/harness/bond.vy) and the test jury
(tests/harness/proof_jury.vy), each naming the bounty as a client before it
is deployed, as the deployment does; and the Solidity reference
(nox/package/contracts/src/NoxProofBounty.sol) on its own bond and jury of
the same kind. Ids and commitments are derived here from PROOF-BOUNTY.md,
not read from the contract."""

import json
import os

import boa
from boa.contracts.abi.abi_contract import ABIContractFactory
from eth_abi import encode
from eth_utils import keccak

from conftest import HERE, SRC, nox_load
from market import next_address

DAY = 86400
SEAT = 10**18
JURY_FEE = 10**17 + 3
RELEASE = keccak(b"release")
PROOF_BOUNTY_TAG = keccak(b"NONOS.nox.proof.bounty.v1")
PROOF_COMMIT_TAG = keccak(b"NONOS.nox.proof.commit.v1")
SEAL_BYTES5 = keccak(b"seal(bytes32,bytes32,bytes[5])")[:4]
ARTIFACT = os.path.join(HERE, "..", "..", "package", "contracts", "out", "NoxProofBounty.sol",
                        "NoxProofBounty.json")
ROLE = boa.env.generate_address("bounty-timelock")


class World:
    """The bounty, its bond and its jury, and the machines enrolled on it."""

    def __init__(self, bounty, bond, jury, token, treasury):
        self.b, self.bond, self.jury, self.token, self.treasury = bounty, bond, jury, token, treasury
        self.machines = {}

    def enrol(self, seed, bond=100 * SEAT):
        op = boa.env.generate_address("op-" + seed)
        mid = keccak(b"machine-" + seed.encode())
        self.bond.enrol(mid, op, RELEASE, bond)
        self.machines[mid] = op
        return mid, op


def _parts(token, seat):
    eoa = str(boa.env.eoa)
    bond = nox_load(os.path.join(HERE, "harness", "bond.vy"), boa.env.generate_address("s"), seat)
    jury = nox_load(os.path.join(HERE, "harness", "proof_jury.vy"))
    bond.pair_jury(jury.address, token.address)
    at = next_address(eoa, 0)
    bond.set_client(at, True)
    jury.name_clients([at])
    return bond, jury, at


def deploy(token, fee=JURY_FEE, seat=SEAT):
    """The Vyper bounty: it names no treasury and burns what one received
    (review T1), so its World has none."""
    bond, jury, at = _parts(token, seat)
    b = nox_load(os.path.join(SRC, "NoxProofBounty.vy"), bond.address, jury.address, fee)
    assert b.address == at
    return World(b, bond, jury, token, None)


def deploy_reference(token, treasury, fee=JURY_FEE, seat=SEAT):
    bond, jury, at = _parts(token, seat)
    with open(ARTIFACT) as f:
        art = json.load(f)
    args = encode(["address"] * 6 + ["uint256"],
                  [token.address, bond.address, jury.address, treasury, ROLE, ROLE, fee])
    addr, _ = boa.env.deploy_code(bytecode=bytes.fromhex(art["bytecode"]["object"][2:]) + args)
    assert str(addr) == at
    ref = ABIContractFactory.from_abi_dict(art["abi"], name="NoxProofBountyRef").at(addr)
    return World(ref, bond, jury, token, treasury)


def bounty_id(bounty, poster, nonce):
    return keccak(encode(["bytes32", "uint256", "address", "address", "uint256"],
                         [PROOF_BOUNTY_TAG, boa.env.evm.patch.chain_id, str(bounty), str(poster),
                          nonce]))


def proof_commit(bid, mid, proof_hash, salt):
    return keccak(encode(["bytes32"] * 5, [PROOF_COMMIT_TAG, bid, mid, proof_hash, salt]))


def seal_calldata(bid, pid, wraps):
    """seal(bytes32,bytes32,bytes[5]) as the OS encodes it."""
    return SEAL_BYTES5 + encode(["bytes32", "bytes32", "bytes[5]"], [bid, pid, list(wraps)])


def now():
    return boa.env.evm.patch.timestamp
